use crate::Attempt;
use crate::HAND;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

pub fn return_the_chosen(
    payment: &mut stack::CostPayment<'_, '_>,
    chosen: stack::ReturnedChosen,
    cause: rules::EventId,
) {
    let returned_owner = payment
        .chosen_returned
        .get(*chosen)
        .ok()
        .and_then(|(_controller, owner, _attacking, _blocked)| owner.copied());
    if let (Ok(in_zone), Some(_owner), Some(hand)) = (
        payment.in_zones.get(*chosen),
        returned_owner,
        returned_owner.and_then(|owner| {
            let cards::Owner(owner) = owner;
            payment.zones.find(HAND, Some(owner))
        }),
    ) {
        payment.announcer.zone_moves.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: *chosen,
            from: Some(**in_zone),
            to: hand,
            cause,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        }));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::zones;

    use super::return_the_chosen;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let chosen = stack::ReturnedChosen(*bears);
        game.app
            .world_mut()
            .run_system_once(move |mut payment: stack::CostPayment<'_, '_>| {
                return_the_chosen(&mut payment, chosen, rules::EventId("601.2h/pay"));
            })
            .unwrap();
        game.tick();
        game.tick();
        let hand = game.zone_entity(p1, HAND).expect("p1 hand");
        assert!(
            game.get::<zones::LeftZone>(*chosen).is_some_and(|left| {
                game.get::<zones::InZone>(*left).is_some_and(|zone| *zone == hand)
            }),
            "the chosen creature is returned to its owner's hand"
        );
        Ok(())
    }
}
