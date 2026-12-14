use bevy::prelude::Entity;
use frogmyr::Program;
use frogmyr::Term;
use frogmyr::Value;

use vocabulary::logic::event::Event;

use crate::cards;
use crate::events;
use crate::legality;
use crate::players;
use crate::rules;

pub fn match_cast_triggers(
    answers: &rules::Rules,
    event: &events::Cast,
) -> Result<Vec<legality::TriggerMatch>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let is_trace_enabled =
        bevy::log::tracing::enabled!(target: "verdigris::603.2/datalog", bevy::log::Level::TRACE);
    let mut timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let mut sources: Vec<Entity> = answers
        .entities
        .iter()
        .filter(|entity| {
            entity.get::<cards::OnBattlefield>().is_some()
                && answers.definitions.get(entity.id()).is_ok()
        })
        .map(|entity| entity.id())
        .collect();
    sources.sort();
    let mut program_rules = Vec::new();
    let mut controllers: Vec<(Entity, players::PlayerId)> = Vec::new();
    for source in sources {
        if let Some(found) = answers.entities.get(source).ok()
            && let Some(you) = found
                .get::<cards::Controller>()
                .map(|controller| **controller)
                .or_else(|| found.get::<cards::Owner>().map(|owner| **owner))
        {
            controllers.push((source, you));
        }
        let characteristics = answers.characteristics(source, true);
        for (ability_ordinal, ability) in characteristics.triggered_abilities.iter().enumerate() {
            let Some(binding) = L::cast_trigger_binding(answers, event, ability)? else {
                continue;
            };
            let key = legality::TriggerRulesKey {
                event: *events::Cast::ID,
                source,
                ability: ability.clone(),
                ability_ordinal,
                binding,
            };
            let cached = L::trigger_rules_cache(key, || {
                L::compile_cast_trigger(source, ability, ability_ordinal, binding)
            })?;
            if let Some(compiled) = cached.rules.as_ref() {
                program_rules.extend(compiled.iter().cloned());
            }
        }
    }
    let compile_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    let program = Program {
        rules: program_rules,
    }
    .canonical();
    let mut needed = program.base_relations();
    needed.remove(&L::CAST_TRIGGER_CANDIDATE);
    timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let mut facts = L::project_facts_for(answers, event.caster, &needed)?;
    let project_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    let _ = facts.add(
        L::CAST_TRIGGER_CANDIDATE,
        vec![
            Value::Entity(event.spell.to_bits()),
            Value::Entity(event.caster.to_bits()),
        ],
    );
    for (source, you) in controllers {
        let tuple = vec![
            Value::Entity(source.to_bits()),
            Value::Entity(you.to_bits()),
        ];
        let _ = facts.add(L::CONTROLLER, tuple);
    }
    timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let derived = program.evaluate(&facts)?;
    let eval_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    timed_from = is_trace_enabled.then(bevy::platform::time::Instant::now);
    let mut found = Vec::new();
    for row in derived.matching(
        &L::CAST_TRIGGER_MATCH,
        &[Term::Var("Src"), Term::Var("Ord"), Term::Var("Holder")],
    ) {
        if let (Some(Value::Entity(source)), Some(Value::Int(ordinal)), Some(Value::Entity(holder))) =
            (row.first(), row.get(1), row.get(2))
            && let Ok(ordinal) = usize::try_from(*ordinal)
        {
            found.push(legality::TriggerMatch {
                source: Entity::from_bits(*source),
                ability_ordinal: ordinal,
                holder: Entity::from_bits(*holder),
            });
        }
    }
    found.sort();
    found.dedup();
    let extract_us = timed_from.map_or(0, |started| started.elapsed().as_micros());
    bevy::log::trace!(target: "verdigris::603.2/datalog",
        matches = found.len(), compile_us, project_us, eval_us, extract_us, "cast trigger matching");
    Ok(found)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::players;
    use crate::testing::Card;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use vocabulary::testing::MONASTERY_SWIFTSPEAR;

    use super::match_cast_triggers;

    #[test]
    fn test_usage() -> TestResult {
        const MONASTERY_SWIFTSPEAR_CARD: Card = Card::from_reference(MONASTERY_SWIFTSPEAR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MONASTERY_SWIFTSPEAR_CARD]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [swiftspear] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR_CARD)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [their_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bolt).targeting(their_bears)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.read_rules(|answers, _legal| {
            let event = events::Cast {
                spell: *bolt_on_stack,
                caster: players::PlayerId(*p1),
            };
            assert_eq!(
                match_cast_triggers(answers, &event),
                Ok(vec![legality::TriggerMatch {
                    source: *swiftspear,
                    ability_ordinal: 0,
                    holder: *bolt_on_stack,
                }])
            );
        })
        .unwrap();
        Ok(())
    }
}
