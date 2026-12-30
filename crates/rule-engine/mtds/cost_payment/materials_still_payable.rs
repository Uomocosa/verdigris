use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::players;
use crate::stack;
use magic_vocabulary::terms;

pub fn materials_still_payable(
    payment: &stack::CostPayment<'_, '_>,
    chosen: &stack::ExiledMaterialsChosen,
    spec: &terms::ExileMaterials,
    player: players::PlayerId,
) -> bool {
    let count = u32::try_from(chosen.objects.len()).unwrap_or(u32::MAX);
    let within = count >= spec.minimum && spec.maximum.is_none_or(|maximum| count <= maximum);
    let still_payable = within
        && chosen.objects.iter().all(|material| {
            let Ok(in_zone) = payment.in_zones.get(*material) else {
                return false;
            };
            let Ok((controller, owner, ..)) = payment.chosen_returned.get(*material) else {
                return false;
            };
            let on_battlefield = payment.zones.contains(BATTLEFIELD, **in_zone)
                && controller.is_some_and(|held| **held == player);
            let in_graveyard = payment.zones.contains(GRAVEYARD, **in_zone)
                && owner.is_some_and(|held| **held == player);
            on_battlefield || in_graveyard
        });
    if !still_payable {
        bevy::log::trace!(target: "verdigris::702.167a", ?chosen, ?player, "a chosen material is no longer exilable for the craft cost; the activation is undone");
    }
    still_payable
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::stack;
    use crate::testing::*;
    use magic_vocabulary::card_text;
    use magic_vocabulary::terms;

    use super::materials_still_payable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([SKY_SKIFF]).graveyard([BONESPLITTER]), P2]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bonesplitter] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BONESPLITTER)?;
        let spec =
            terms::ExileMaterials::exactly(2, card_text::card_type(terms::CardType::Artifact));
        let chosen = stack::ExiledMaterialsChosen {
            objects: vec![*skiff, *bonesplitter],
        };
        let payable = game
            .app
            .world_mut()
            .run_system_once(move |payment: stack::CostPayment<'_, '_>| {
                materials_still_payable(&payment, &chosen, &spec, p1.id)
            })
            .unwrap();
        assert!(payable, "one controlled permanent and one graveyard card");
        let short = stack::ExiledMaterialsChosen {
            objects: vec![*skiff],
        };
        let spec =
            terms::ExileMaterials::exactly(2, card_text::card_type(terms::CardType::Artifact));
        let payable = game
            .app
            .world_mut()
            .run_system_once(move |payment: stack::CostPayment<'_, '_>| {
                materials_still_payable(&payment, &short, &spec, p1.id)
            })
            .unwrap();
        assert!(!payable, "one material cannot pay for two");
        Ok(())
    }
}
