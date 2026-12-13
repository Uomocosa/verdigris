use crate::players;
use crate::rules;
use crate::stack;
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
        .find(zones::ZoneName::Stack, None)
        .is_none_or(|stack| !answers.in_zone.iter().any(|in_zone| **in_zone == stack))
    {
        for player in players_in_game {
            let _ = facts.add(
                legality::DatalogLegality::STACK_EMPTY,
                vec![Value::Entity(player.to_bits())],
            );
        }
    }
    for entity in answers.entities.iter() {
        let Some(in_zone) = entity.get::<zones::InZone>() else {
            continue;
        };
        let Ok((_, zone, _)) = answers.zones.get(**in_zone) else {
            continue;
        };
        if *zone != zones::ZoneName::Stack {
            continue;
        }
        let source = entity
            .get::<stack::AbilityOnStack>()
            .map_or_else(|| entity.id(), |ability| ability.source);
        let _ = facts.add(
            legality::DatalogLegality::SOURCE_OF,
            vec![
                Value::Entity(entity.id().to_bits()),
                Value::Entity(source.to_bits()),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::legality;
    use crate::mana;
    use crate::players;
    use crate::rules;
    use crate::testing::DOOM_BLADE;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::{BATTLEFIELD, HAND};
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

    #[test]
    fn a_spell_on_the_stack_is_its_own_source() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(blade).targeting(bears)])?;
        let [blade_on_stack] = game.stack().exactly::<1>(DOOM_BLADE)?;
        game.read_rules(|answers, _legal| {
            let players_in_game = answers.players_in_game(rules::Players::All, None);
            let mut facts = Facts::default();
            stack_facts(answers, &mut facts, &players_in_game);
            assert!(facts.contains(
                &legality::DatalogLegality::SOURCE_OF,
                &[
                    Value::Entity(blade_on_stack.to_bits()),
                    Value::Entity(blade_on_stack.to_bits()),
                ]
            ));
        })
        .unwrap();
        Ok(())
    }
}
