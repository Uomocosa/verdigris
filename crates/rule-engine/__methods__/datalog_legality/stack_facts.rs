use crate::players;
use crate::rules;
use crate::zones;
use frogmyr::Facts;
use frogmyr::Value;

use crate::legality;

pub fn stack_facts(
    answers: &rules::Rules,
    facts: &mut Facts,
    players_in_game: &[players::PlayerId],
) {
    if answers
        .zones
        .find(zones::SharedZone::Stack, None)
        .is_none_or(|stack| !answers.in_zone.iter().any(|in_zone| **in_zone == stack))
    {
        for player in players_in_game {
            let _ = facts.add(
                legality::DatalogLegality::STACK_EMPTY,
                vec![Value::Entity(player.to_bits())],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::legality;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Value;

    use super::stack_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let players_in_game = answers.players_in_game(rules::Players::All, None);
            let mut facts = Facts::default();
            stack_facts(answers, &mut facts, &players_in_game);
            assert!(facts.contains(
                &legality::DatalogLegality::STACK_EMPTY,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
