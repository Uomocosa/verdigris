use crate::effects;
use crate::legality;
use crate::rules;

pub fn legality_change_holders(answers: &rules::Rules) -> legality::Holders {
    let mut allows = Vec::new();
    let mut restricts = Vec::new();
    for found in answers.entities.iter() {
        let entity = found.id();
        for modification in answers.mods(entity) {
            let effects::Modification::Rule(change) = modification else {
                continue;
            };
            match &change.change {
                rules::Change::Allow { .. } => {
                    allows.push((entity, change.target));
                }
                rules::Change::Restrict { restriction, .. } => {
                    restricts.push((entity, change.target, restriction.id));
                }
                _ => {}
            }
        }
    }
    legality::Holders { allows, restricts }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::legality_change_holders;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([WALL_OF_STONE, GRIZZLY_BEARS]), P2]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let holders = legality_change_holders(&answers);
                let attack = holders.for_event::<events::Attack>();
                assert!(attack.contains(&*wall));
                assert!(!attack.contains(&*bears));
                let declare_blocker = holders.for_event::<events::DeclareBlocker>();
                assert!(!declare_blocker.contains(&*wall));
                assert!(!declare_blocker.contains(&*bears));
            })
            .unwrap();

        let (mut game, [p1, _]) =
            MockGame::new([P1.battlefield([TEST_RULE_ALLOWANCE, GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let holders = legality_change_holders(&answers);
                let test_rule = holders.for_event::<TestRule>();
                assert!(test_rule.contains(&*bears));
                let attack = holders.for_event::<events::Attack>();
                assert!(!attack.contains(&*bears));
            })
            .unwrap();
        Ok(())
    }
}
