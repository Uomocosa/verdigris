use bevy::prelude::Entity;

use crate::datalog;
use crate::players;
use crate::rules;
use magic_vocabulary::terms;

pub fn enough_exile_materials_candidates(
    answers: &datalog::Answers,
    source: Entity,
    player: players::PlayerId,
    spec: &terms::ExileMaterials,
) -> Option<u32> {
    let choice = datalog::Solver::exile_materials_choice(player, None, source, spec);
    let candidates = datalog::Solver::pick_candidates(answers, &choice, player).ok()?;
    let legal =
        candidates.into_iter().filter(|(_, legality)| *legality == rules::Legality::Legal).count();
    let legal = u32::try_from(legal).unwrap_or(u32::MAX);
    (legal >= spec.minimum).then_some(legal)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::enough_exile_materials_candidates;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]).graveyard([BONESPLITTER]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let spec = terms::ExileMaterials::exactly(
            2,
            magic_vocabulary::card_text::card_type(terms::CardType::Artifact),
        );
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert_eq!(
                    enough_exile_materials_candidates(&answers, *bears, p1.id, &spec),
                    Some(2),
                    "one permanent and one graveyard card make two materials"
                );
                assert_eq!(
                    enough_exile_materials_candidates(&answers, *skiff, p1.id, &spec),
                    None,
                    "the source itself is never a material (702.167a exiles it separately), so only the graveyard card is left"
                );
                let three = terms::ExileMaterials::exactly(
                    3,
                    magic_vocabulary::card_text::card_type(terms::CardType::Artifact),
                );
                assert_eq!(
                    enough_exile_materials_candidates(&answers, *bears, p1.id, &three),
                    None,
                    "two materials cannot pay for three"
                );
            })
            .unwrap();
        Ok(())
    }
}
