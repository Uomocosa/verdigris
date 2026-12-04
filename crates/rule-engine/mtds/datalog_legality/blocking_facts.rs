use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use frogmyr::Facts;
use frogmyr::Value;

use crate::legality;

pub fn blocking_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    let Some(blocking) =
        answers.entities.get(entity).ok().and_then(|found| found.get::<cards::Blocking>())
    else {
        return;
    };
    for attacker in blocking.attackers() {
        let _ = facts.add(
            legality::DatalogLegality::BLOCKING,
            vec![
                Value::Entity(entity.to_bits()),
                Value::Entity(attacker.to_bits()),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::legality;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::turns;
    use frogmyr::Facts;
    use frogmyr::Value;

    use super::blocking_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, rats)])])?;
        game.read_rules(|answers, _legal| {
            let mut blocker_facts = Facts::default();
            blocking_facts(answers, &mut blocker_facts, *bears);
            assert!(
                blocker_facts.contains(
                    &legality::DatalogLegality::BLOCKING,
                    &[
                        Value::Entity(bears.to_bits()),
                        Value::Entity(rats.to_bits()),
                    ]
                ),
                "the blocker points at the attacker it blocks"
            );
            let mut attacker_facts = Facts::default();
            blocking_facts(answers, &mut attacker_facts, *rats);
            assert!(
                !attacker_facts.contains(
                    &legality::DatalogLegality::BLOCKING,
                    &[
                        Value::Entity(rats.to_bits()),
                        Value::Entity(bears.to_bits()),
                    ]
                ),
                "the attacker blocks nothing"
            );
        })
        .unwrap();
        Ok(())
    }
}
