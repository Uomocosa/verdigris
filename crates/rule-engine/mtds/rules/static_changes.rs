use bevy::prelude::Entity;

use crate::abilities::traits::continuous_applies_ext::ContinuousAppliesExt;
use crate::effects;
use crate::rules;
use vocabulary::terms;

pub fn static_changes(answers: &rules::Rules, entity: Entity) -> Vec<rules::RuleChange> {
    let mut timed: Vec<(u64, rules::RuleChange)> = Vec::new();
    for (source, _definition, in_zone) in answers.static_sources.iter() {
        let stamp = answers
            .entities
            .get(source)
            .ok()
            .and_then(|found| found.get::<effects::SourceTimestamp>().map(|stamp| **stamp))
            .unwrap_or(u64::MAX);
        for ability in answers.continuous_abilities(source) {
            let effects::Modification::Rule(change) = &ability.modification else {
                continue;
            };
            let source_is_instant_or_sorcery_spell = answers.is_on_stack(source)
                && answers.characteristics(source, false).types.iter().any(|card_type| {
                    matches!(
                        card_type,
                        terms::CardType::Instant | terms::CardType::Sorcery
                    )
                });
            let zones_this_change_functions_from: &[terms::ZoneName] =
                if source_is_instant_or_sorcery_spell
                    && matches!(
                        &change.change,
                        rules::Change::Instead { .. }
                            | rules::Change::Modify { .. }
                            | rules::Change::Prevent { .. }
                    )
                {
                    &[terms::ZoneName::Battlefield, terms::ZoneName::Stack]
                } else {
                    &[terms::ZoneName::Battlefield]
                };
            if answers.functions_in_zone(&ability, **in_zone, zones_this_change_functions_from)
                && ability.applies(answers, source, entity)
            {
                bevy::log::trace!(
                    target: "verdigris::702.89a",
                    ?source,
                    ?entity,
                    "continuous ability applies"
                );
                timed.push((stamp, change.clone()));
            }
        }
    }
    timed.sort_by_key(|(stamp, _)| *stamp);
    timed.into_iter().map(|(_, change)| change).collect()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::logic::Event;

    use super::static_changes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]),
            P2.battlefield([LEYLINE_OF_THE_VOID]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    static_changes(&answers, *bolt),
                    vec![rules::RuleChange {
                        target: rules::Target::event::<events::MoveToZone>(),
                        change: rules::Change::Instead {
                            holder: events::MoveToZone::OBJECT.into(),
                            when: rules::Condition::from(vocabulary::PUT_INTO_GRAVEYARD)
                                .of(events::MoveToZone::HOLDER),
                            then: rules::Then::Effects(vec![events::MoveToZone::OBJECT.exile()]),
                        },
                    }]
                );
            })
            .unwrap();
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REALITY_RIPPLE]).mana_pool(mana![1, U]).battlefield([PLATINUM_ANGEL]),
            P2,
        ]);
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [angel] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PLATINUM_ANGEL)?;
        let player = p1.id;
        let cant_lose = |game: &mut MockGame| {
            game.app
                .world_mut()
                .run_system_once(move |answers: rules::Rules| {
                    static_changes(&answers, *player)
                        .iter()
                        .any(|change| matches!(change.change, rules::Change::Restrict { .. }))
                })
                .unwrap()
        };
        assert!(
            cant_lose(&mut game),
            "Platinum Angel stops its controller losing"
        );
        game.play([
            p1.cast(ripple).targeting(angel).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.has::<cards::PhasedOut>(angel), "702.26b status");
        assert!(
            !cant_lose(&mut game),
            "702.26b: a phased-out permanent affects nothing else in the game"
        );
        Ok(())
    }
}
