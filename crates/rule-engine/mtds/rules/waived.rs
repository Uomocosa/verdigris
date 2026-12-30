use std::collections::HashMap;

use bevy::prelude::Entity;

use crate::rules;
use magic_vocabulary::logic::event::Event;

pub fn waived<E: Event>(
    answers: &rules::Rules,
    event: &E,
    target: rules::Target,
    unwaivable: bool,
    proposal: Option<&HashMap<Entity, u32>>,
) -> bool {
    if unwaivable {
        return false;
    }
    answers.holder_changes(event, target).iter().any(|change| match change {
        rules::Change::AsThough { .. } => true,
        rules::Change::Allow { when, .. } => {
            answers.eval_with_proposal(&when.bind(event), event, None, proposal, false)
        }
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::waived;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([TEST_RULE_WAIVER, GRIZZLY_BEARS]), P2]);
        let [waiver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RULE_WAIVER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let waived_event = TestRule {
                    attacker: *waiver,
                    player: p1.id,
                };
                let plain_event = TestRule {
                    attacker: *bears,
                    player: p1.id,
                };
                assert!(waived(
                    &answers,
                    &waived_event,
                    rules::Target::Restriction(UNTAPPED),
                    false,
                    None,
                ));
                assert!(!waived(
                    &answers,
                    &waived_event,
                    rules::Target::Restriction(UNTAPPED),
                    true,
                    None,
                ));
                assert!(!waived(
                    &answers,
                    &plain_event,
                    rules::Target::Restriction(UNTAPPED),
                    false,
                    None,
                ));
            })
            .unwrap();
        Ok(())
    }
}
