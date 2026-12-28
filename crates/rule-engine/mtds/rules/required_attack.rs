use bevy::prelude::Entity;

use crate::events;
use crate::players;
use crate::rules;

pub fn required_attack(answers: &rules::Rules, entity: Entity) -> bool {
    let changes = answers.changes(entity, rules::Target::event::<events::Attack>());
    if changes.contains(&rules::Change::Must) {
        return true;
    }
    let defending =
        answers.entities.iter().find_map(|e| e.get::<players::DefendingPlayer>().map(|_| e.id()));
    changes.iter().any(|change| {
        matches!(change, rules::Change::MustAttack { defender: rules::ArgRef::Entity(player) } if Some(*player) == defending)
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::testing::*;

    use super::required_attack;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([IRON_GOLEM, GRIZZLY_BEARS]), P2]);
        let [golem] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IRON_GOLEM)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            assert!(required_attack(&answers.rules, golem.into()));
            assert!(!required_attack(&answers.rules, bears.into()));
        })
        .unwrap();
        Ok(())
    }
}
