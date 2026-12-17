use crate::rules;
use vocabulary::logic::event::Event;

pub fn defines<D: vocabulary::logic::RoleSet, E: Event>(
    answers: &rules::Rules,
    definition: &rules::Definition<D>,
    event: &E,
) -> bool {
    let holder = match answers.resolve(E::HOLDER, event) {
        Some(rules::ArgValue::Entity(found)) => Some(found),
        Some(rules::ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
        Some(rules::ArgValue::Player(player)) => Some(*player),
        _ => None,
    };
    let erased: rules::Definition = rules::Definition::from((**definition).clone());
    answers.eval(&erased, event, holder)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::defines;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [plain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let one_from_rats = events::AssignCombatDamage {
                    target: *bears,
                    source: *rats,
                    amount: 1,
                };
                let one_from_plain = events::AssignCombatDamage {
                    source: *plain,
                    ..one_from_rats
                };
                let two_from_plain = events::AssignCombatDamage {
                    amount: 2,
                    ..one_from_plain
                };
                assert!(defines(&answers, &rules::LETHAL_DAMAGE, &one_from_rats));
                assert!(!defines(&answers, &rules::LETHAL_DAMAGE, &one_from_plain));
                assert!(defines(&answers, &rules::LETHAL_DAMAGE, &two_from_plain));
            })
            .unwrap();
        Ok(())
    }
}
