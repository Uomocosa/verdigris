use bevy::prelude::Entity;

use crate::cards;
use crate::datalog;
use crate::players;
use crate::rules;
use magic_vocabulary::terms;

pub fn enough_tap_others_candidates(
    answers: &datalog::Answers,
    source: Entity,
    player: players::PlayerId,
    spec: terms::TapOthers,
) -> Option<u32> {
    let choice = datalog::Solver::tap_others_choice(player, None, source, spec, u32::MAX);
    let candidates = datalog::Solver::pick_candidates(answers, &choice, player).ok()?;
    let legal: Vec<Entity> = candidates
        .into_iter()
        .filter_map(|(entity, legality)| (legality == rules::Legality::Legal).then_some(entity))
        .collect();
    match spec {
        terms::TapOthers::TotalPower(at_least) => {
            let total: i32 = legal
                .iter()
                .filter_map(|entity| {
                    answers
                        .rules
                        .entities
                        .get(*entity)
                        .ok()
                        .and_then(|found| found.get::<cards::EffectivePT>().copied())
                })
                .map(|pt| pt.power.max(0))
                .sum();
            (total >= i32::try_from(*at_least).unwrap_or(i32::MAX))
                .then(|| u32::try_from(legal.len()).unwrap_or(u32::MAX))
        }
        terms::TapOthers::OneOther => (!legal.is_empty()).then_some(1),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::enough_tap_others_candidates;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]), P2]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert_eq!(
                    enough_tap_others_candidates(
                        &answers,
                        *skiff,
                        p1.id,
                        terms::TapOthers::TotalPower(terms::TotalPower(1))
                    ),
                    Some(1)
                );
                assert_eq!(
                    enough_tap_others_candidates(
                        &answers,
                        *skiff,
                        p1.id,
                        terms::TapOthers::TotalPower(terms::TotalPower(3))
                    ),
                    None
                );
                assert_eq!(
                    enough_tap_others_candidates(
                        &answers,
                        *skiff,
                        p1.id,
                        terms::TapOthers::OneOther
                    ),
                    Some(1),
                    "702.184a: one other creature is enough, whatever its power"
                );
            })
            .unwrap();
        Ok(())
    }
}
