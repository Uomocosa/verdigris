use vocabulary::logic::event::Event;

use crate::rules;

pub fn eval_count_of<E: Event>(
    answers: &rules::Rules,
    filter: &rules::Condition,
    comparison: &rules::Comparison,
    event: &E,
) -> bool {
    let matching = answers
        .entities
        .iter()
        .filter(|candidate| answers.eval(filter, event, Some(candidate.id())))
        .count();
    i32::try_from(matching).is_ok_and(|narrow| comparison.holds(narrow))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::effects;
    use crate::rules;
    use crate::testing::*;

    use super::eval_count_of;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let tapped = TestRule {
                    attacker: *bears,
                    player: p1.id,
                };
                let creatures = effects::Filter::card_type(cards::CardType::Creature);
                assert!(eval_count_of(
                    &answers,
                    &creatures,
                    &rules::exactly(25),
                    &tapped
                ));
                assert!(!eval_count_of(
                    &answers,
                    &creatures,
                    &rules::exactly(24),
                    &tapped
                ));
            })
            .unwrap();
        Ok(())
    }
}
