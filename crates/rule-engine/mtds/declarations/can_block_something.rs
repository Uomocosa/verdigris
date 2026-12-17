use bevy::prelude::Entity;

use crate::cards;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn can_block_something(
    answers: &datalog::Answers,
    player: players::PlayerId,
    blocker: Entity,
    failures: &mut datalog::TranslationFailures,
) -> bool {
    let is_attacking = |attacker: Entity| {
        answers
            .rules
            .entities
            .get(attacker)
            .is_ok_and(|entity| entity.contains::<cards::Attacking>())
    };
    answers.rules.entities.iter().any(|attacker| {
        is_attacking(attacker.id())
            && datalog::Solver::legality_or_illegal(
                answers,
                &events::DeclareBlocker {
                    blocker,
                    attacker: attacker.id(),
                    player,
                },
                player,
                failures,
            ) == Some(rules::Legality::Legal)
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::declarations;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
        ])?;
        game.read_rules(|answers, _| {
            let mut failures = datalog::TranslationFailures::default();
            assert!(declarations::Declarations::can_block_something(
                answers,
                p2.id,
                *bears_2,
                &mut failures
            ));
        })
        .unwrap();
        Ok(())
    }
}
