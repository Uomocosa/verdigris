use bevy::prelude::Entity;

use crate::datalog;
use crate::players;
use crate::rules;
use vocabulary::logic;

pub fn return_candidates(
    answers: &datalog::Answers,
    source: Entity,
    player: players::PlayerId,
    filter: &logic::Filter,
) -> Option<u32> {
    let choice = datalog::Solver::return_to_hand_choice(player, None, source, filter.clone());
    let candidates = datalog::Solver::pick_candidates(answers, &choice, player).ok()?;
    let legal =
        candidates.into_iter().filter(|(_, legality)| *legality == rules::Legality::Legal).count();
    (legal >= 1).then(|| u32::try_from(legal).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::effects;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::return_candidates;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let filter = effects::Filter::permanent()
            & effects::Filter::card_type(terms::CardType::Creature)
            & effects::Filter::controlled_by(rules::Players::You);
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert_eq!(return_candidates(&answers, *bears, p1.id, &filter), Some(1));
                let none = effects::Filter::permanent()
                    & effects::Filter::controlled_by(rules::Players::Opponents);
                assert_eq!(return_candidates(&answers, *bears, p1.id, &none), None);
            })
            .unwrap();
        Ok(())
    }
}
