use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

use frogmyr::Rule;

use crate::legality;

const TRIGGER_RULES_CACHE_CAPACITY: usize = 4096;

pub fn trigger_rules_cache(
    key: legality::TriggerRulesKey,
    compile_trigger_rules: impl FnOnce() -> Result<Option<Vec<Rule>>, legality::TranslationError>,
) -> Result<legality::CachedTriggerRules, legality::TranslationError> {
    let source = key.source;
    let ordinal = key.ability_ordinal;
    let cache = legality::TRIGGER_RULES_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let hit = cache.lock().map_or(None, |guarded| {
        guarded.get(&key).map(|rules| (Arc::clone(rules), guarded.len()))
    });
    if let Some((rules, cache_size)) = hit {
        let is_cache_hit = true;
        #[cfg(debug_assertions)]
        let recompiled = compile_trigger_rules()?;
        #[cfg(debug_assertions)]
        debug_assert_eq!(
            *rules, recompiled,
            "trigger rules cache stale for {source:?}#{ordinal}"
        );
        bevy::log::trace!(
            target: "verdigris::datalog::trigger_cache",
            ?source,
            ordinal,
            hit = is_cache_hit,
            size = cache_size,
            "trigger rules cache"
        );
        return Ok(legality::CachedTriggerRules {
            rules,
            is_cache_hit,
            cache_size,
        });
    }
    let rules = Arc::new(compile_trigger_rules()?);
    let cache_size = cache.lock().map_or(0, |mut guarded| {
        if guarded.len() > TRIGGER_RULES_CACHE_CAPACITY {
            bevy::log::trace!(
                target: "verdigris::datalog::trigger_cache",
                ?source,
                ordinal,
                size = guarded.len(),
                "trigger rules cache cleared"
            );
            guarded.clear();
        }
        let _ = guarded.entry(key).or_insert_with(|| Arc::clone(&rules));
        guarded.len()
    });
    let is_cache_hit = false;
    bevy::log::trace!(
        target: "verdigris::datalog::trigger_cache",
        ?source,
        ordinal,
        hit = is_cache_hit,
        size = cache_size,
        "trigger rules cache"
    );
    Ok(legality::CachedTriggerRules {
        rules,
        is_cache_hit,
        cache_size,
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::testing::Card;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use vocabulary::logic::event::Event;
    use vocabulary::testing::AKRASAN_SQUIRE;
    use vocabulary::testing::MONASTERY_SWIFTSPEAR;

    use super::trigger_rules_cache;

    #[test]
    fn test_usage() -> TestResult {
        const SWIFTSPEAR_CARD: Card = Card::from_reference(MONASTERY_SWIFTSPEAR);
        const SQUIRE_CARD: Card = Card::from_reference(AKRASAN_SQUIRE);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SWIFTSPEAR_CARD, SQUIRE_CARD])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [swiftspear] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SWIFTSPEAR_CARD)?;
        let [squire] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SQUIRE_CARD)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(their_bears)])?;
        game.read_rules(|answers, _legal| {
            use legality::DatalogLegality as L;

            let prowess_ability =
                answers.characteristics(*swiftspear, true).triggered_abilities[0].clone();
            let exalted_ability =
                answers.characteristics(*squire, true).triggered_abilities[0].clone();
            let prowess_binding = legality::TriggerBinding {
                subject_var: L::SPELL_VAR,
                is_definition_waived: false,
            };
            let prowess_key = legality::TriggerRulesKey {
                event: *events::Cast::ID,
                source: *swiftspear,
                ability: prowess_ability.clone(),
                ability_ordinal: 0,
                binding: prowess_binding,
            };
            let first = trigger_rules_cache(prowess_key.clone(), || {
                L::compile_cast_trigger(*swiftspear, &prowess_ability, 0, prowess_binding)
            })
            .unwrap();
            assert!(!first.is_cache_hit, "the first prowess key compiles");
            assert!(first.rules.is_some(), "prowess compiles trigger rules");
            let size_after_first = first.cache_size;
            let second = trigger_rules_cache(prowess_key, || {
                L::compile_cast_trigger(*swiftspear, &prowess_ability, 0, prowess_binding)
            })
            .unwrap();
            assert!(second.is_cache_hit, "the same prowess key hits");
            assert_eq!(second.cache_size, size_after_first);
            assert_eq!(second.rules, first.rules);
            let exalted_binding = legality::TriggerBinding {
                subject_var: L::ATTACKER_VAR,
                is_definition_waived: false,
            };
            let exalted_key = legality::TriggerRulesKey {
                event: *events::Attack::ID,
                source: *squire,
                ability: exalted_ability.clone(),
                ability_ordinal: 0,
                binding: exalted_binding,
            };
            let third = trigger_rules_cache(exalted_key, || {
                L::compile_attack_trigger(*squire, &exalted_ability, 0, exalted_binding)
            })
            .unwrap();
            assert!(!third.is_cache_hit, "the exalted ability is another key");
            assert_eq!(third.cache_size, size_after_first + 1);
            assert!(third.rules.is_some(), "exalted compiles trigger rules");
        })
        .unwrap();
        Ok(())
    }
}
