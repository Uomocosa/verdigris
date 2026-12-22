use crate::players;
use crate::stack;

pub fn return_still_payable(
    payment: &stack::CostPayment<'_, '_>,
    chosen: stack::ReturnedChosen,
    player: players::PlayerId,
) -> bool {
    let still_payable = payment.chosen_returned.get(*chosen).is_ok_and(
        |(controller, _owner, attacking, blocked)| {
            attacking && !blocked && controller.is_some_and(|controller| **controller == player)
        },
    );
    if !still_payable {
        bevy::log::trace!(target: "verdigris::602.2", ?chosen, ?player, "the chosen creature for a return-to-hand cost is no longer an unblocked attacking creature you control; the activation is undone");
    }
    still_payable
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;

    use super::return_still_payable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let chosen = stack::ReturnedChosen(*bears);
        let payable = game
            .app
            .world_mut()
            .run_system_once(move |payment: stack::CostPayment<'_, '_>| {
                return_still_payable(&payment, chosen, p1.id)
            })
            .unwrap();
        assert!(!payable, "not attacking yet");

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        let payable = game
            .app
            .world_mut()
            .run_system_once(move |payment: stack::CostPayment<'_, '_>| {
                return_still_payable(&payment, chosen, p1.id)
            })
            .unwrap();
        assert!(payable, "an unblocked attacking creature you control");
        Ok(())
    }
}
