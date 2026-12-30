use bevy::prelude::Entity;

use crate::abilities::traits::continuous_applies_ext::ContinuousAppliesExt;
use crate::effects;
use crate::rules;

pub fn static_changes(
    answers: &rules::Rules,
    entity: Entity,
    functioning: &[rules::FunctioningStaticChange],
) -> Vec<rules::RuleChange> {
    functioning
        .iter()
        .filter_map(|found| {
            let effects::Modification::Rule(change) = &found.ability.modification else {
                return None;
            };
            if !found.ability.applies(answers, found.source, entity) {
                return None;
            }
            bevy::log::trace!(
                target: "verdigris::702.89a",
                source = ?found.source,
                ?entity,
                "continuous ability applies"
            );
            Some(change.clone())
        })
        .collect()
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
    use magic_vocabulary::logic::Event;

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
                    static_changes(&answers, *bolt, &answers.functioning_static_changes()),
                    vec![rules::RuleChange {
                        target: rules::Target::event::<events::MoveToZone>(),
                        change: rules::Change::Instead {
                            holder: events::MoveToZone::OBJECT.into(),
                            when: rules::Condition::from(magic_vocabulary::PUT_INTO_GRAVEYARD)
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
                    static_changes(&answers, *player, &answers.functioning_static_changes())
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
