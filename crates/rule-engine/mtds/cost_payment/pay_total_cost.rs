use bevy::prelude::{Commands, Entity};

use crate::Attempt;
use crate::Did;
use crate::EXILE;
use crate::abilities;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use vocabulary::terms;

pub fn pay_total_cost(
    payment: &mut stack::CostPayment<'_, '_>,
    commands: &mut Commands,
    object: Entity,
    unpaid: &stack::UnpaidCost,
    player: players::PlayerId,
    ability: Option<&stack::AbilityOnStack>,
    paid_parts: Option<&stack::UnpaidCastCostParts>,
) -> bool {
    let cause = rules::EventId("601.2h/pay");
    let Ok(mut pool) = payment.pools.get_mut(*player) else {
        return false;
    };
    if !pool.pay(unpaid.mana) {
        return false;
    }
    commands.entity(object).remove::<stack::UnpaidCost>().remove::<stack::CastingStage>();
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
    } else if let Some(paid_parts) = paid_parts {
        commands.entity(object).remove::<stack::UnpaidCastCostParts>();
        let mut chosen = paid_parts.chosen.iter();
        for part in &paid_parts.parts {
            let count = usize::try_from(part.count()).unwrap_or(usize::MAX);
            let part_cards: Vec<Entity> = chosen.by_ref().take(count).copied().collect();
            match part {
                terms::CastCostPart::Exile { .. } => {
                    if let Some(exile) = payment.zones.find(EXILE, None) {
                        for card in part_cards {
                            if let Ok(in_zone) = payment.in_zones.get(card) {
                                payment.announcer.zone_moves.write(Attempt(events::MoveToZone {
                                    object: card,
                                    from: Some(**in_zone),
                                    to: exile,
                                    cause,
                                    counters: Vec::new(),
                                    is_entering_tapped: false,
                                    then: None,
                                }));
                            }
                        }
                    }
                }
                terms::CastCostPart::Discard { .. } => {
                    if !part_cards.is_empty() {
                        payment.announcer.discards.write(Attempt(events::Discard {
                            cards: part_cards,
                            cause,
                        }));
                    }
                }
                terms::CastCostPart::TapCreature { .. } => {
                    for card in part_cards {
                        commands.entity(card).insert(cards::Tapped);
                    }
                }
            }
        }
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
                    )
                },
            )
            .unwrap();
        assert!(paid);
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }
}
