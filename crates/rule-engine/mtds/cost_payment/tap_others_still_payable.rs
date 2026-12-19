use crate::players;
use crate::stack;

pub fn tap_others_still_payable(
    payment: &stack::CostPayment<'_, '_>,
    chosen: &stack::TapOthersChosen,
    player: players::PlayerId,
) -> bool {
    let still_payable = chosen.creatures.iter().all(|entity| {
        payment.chosen_tap_others.get(*entity).is_ok_and(|(controller, tapped)| {
            !tapped && controller.is_some_and(|controller| **controller == player)
        })
    });
    if !still_payable {
        bevy::log::trace!(target: "verdigris::602.2", ?chosen, ?player, "a chosen creature for a tap-others cost is tapped or no longer controlled; the activation is undone");
    }
    still_payable
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::stack;
    use crate::testing::*;

    use super::tap_others_still_payable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let chosen = stack::TapOthersChosen {
            creatures: vec![*bears],
        };
        let payable = game
            .app
            .world_mut()
            .run_system_once(move |payment: stack::CostPayment<'_, '_>| {
                tap_others_still_payable(&payment, &chosen, p1.id)
            })
            .unwrap();
        assert!(payable);

        let (mut tapped_game, [p1, _p2]) =
            MockGame::new([P1.battlefield_tapped([GRIZZLY_BEARS]), P2]);
        let [bears] = tapped_game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let chosen = stack::TapOthersChosen {
            creatures: vec![*bears],
        };
        let payable = tapped_game
            .app
            .world_mut()
            .run_system_once(move |payment: stack::CostPayment<'_, '_>| {
                tap_others_still_payable(&payment, &chosen, p1.id)
            })
            .unwrap();
        assert!(!payable);
        Ok(())
    }
}
