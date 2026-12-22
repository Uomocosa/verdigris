use bevy::prelude::{Commands, Entity};

use crate::Attempt;
use crate::Did;
use crate::EXILE;
use crate::HAND;
use crate::abilities;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

pub fn pay_total_cost(
    payment: &mut stack::CostPayment<'_, '_>,
    commands: &mut Commands,
    object: Entity,
    unpaid: &stack::UnpaidCost,
    player: players::PlayerId,
    ability: Option<&stack::AbilityOnStack>,
    paid_parts: Option<&stack::UnpaidCastCostParts>,
    tap_others: Option<&stack::TapOthersChosen>,
    returned: Option<&stack::ReturnedChosen>,
) -> bool {
    let cause = rules::EventId("601.2h/pay");
    if let Some(chosen) = tap_others
        && !payment.tap_others_still_payable(chosen, player)
    {
        return false;
    }
    if let Some(chosen) = returned
        && !payment.return_still_payable(*chosen, player)
    {
        return false;
    }
    let Some(spent_colors) = payment.colors_spent(player, unpaid.mana) else {
        return false;
    };
    if let Some(chosen) = tap_others {
        for creature in &chosen.creatures {
            commands.entity(*creature).insert(cards::Tapped);
        }
    }
    commands
        .entity(object)
        .remove::<stack::UnpaidCost>()
        .remove::<stack::CastingStage>()
        .remove::<stack::UnpaidPaymentChoices>();
    if ability.is_none() {
        commands.entity(object).insert(spent_colors);
    }
    if let Some(ability) = ability {
        match unpaid.self_cost {
            Some(abilities::SelfCost::Discard) => {
                payment.announcer.discards.write(Attempt(events::Discard {
                    cards: vec![ability.source],
                    cause,
                }));
            }
            Some(abilities::SelfCost::Exile) => {
                if let (Ok(in_zone), Some(exile)) = (
                    payment.in_zones.get(ability.source),
                    payment.zones.find(EXILE, None),
                ) {
                    payment.announcer.zone_moves.write(Attempt(events::MoveToZone {
                        object: ability.source,
                        from: Some(**in_zone),
                        to: exile,
                        cause,
                        counters: Vec::new(),
                        is_entering_tapped: false,
                        enters_face: None,
                        then: None,
                    }));
                }
            }
            Some(abilities::SelfCost::Sacrifice) => {
                payment.announcer.sacrifices.write(Attempt(events::Sacrifice {
                    permanent: ability.source,
                    cause,
                    player,
                    source: ability.source,
                }));
            }
            Some(abilities::SelfCost::Reveal) => {
                bevy::log::debug!(target: "verdigris::701.20a", source = ?ability.source, "revealed as a cost");
            }
            None => {}
        }
        if let Some(chosen) = returned {
            let returned_owner = payment
                .chosen_returned
                .get(**chosen)
                .ok()
                .and_then(|(_controller, owner, _attacking, _blocked)| owner.copied());
            if let (Ok(in_zone), Some(_owner), Some(hand)) = (
                payment.in_zones.get(**chosen),
                returned_owner,
                returned_owner.and_then(|owner| {
                    let cards::Owner(owner) = owner;
                    payment.zones.find(HAND, Some(owner))
                }),
            ) {
                payment.announcer.zone_moves.write(Attempt(events::MoveToZone {
                    object: **chosen,
                    from: Some(**in_zone),
                    to: hand,
                    cause,
                    counters: Vec::new(),
                    is_entering_tapped: false,
                    enters_face: None,
                    then: None,
                }));
            }
        }
    } else if let Some(paid_parts) = paid_parts {
        payment.pay_cast_cost_parts(commands, object, player, paid_parts, cause);
    }
    if let Some(activation) = ability.and_then(|ability| ability.activation) {
        payment.did_activations.write(Did(activation));
    }
    true
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::HAND;
    use crate::cards;
    use crate::cost;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;

    use super::pay_total_cost;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let object = *bolt;
        let unpaid = stack::UnpaidCost {
            mana: cost![R],
            permanent: None,
            self_cost: None,
            tap_others: None,
        };
        let paid = game
            .app
            .world_mut()
            .run_system_once(
                move |mut payment: stack::CostPayment<'_, '_>, mut commands: Commands| {
                    pay_total_cost(
                        &mut payment,
                        &mut commands,
                        object,
                        &unpaid,
                        p1.id,
                        None,
                        None,
                        None,
                        None,
                    )
                },
            )
            .unwrap();
        assert!(paid);
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }
}
