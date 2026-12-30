use bevy::prelude::{Commands, Entity};

use crate::Attempt;
use crate::EXILE;
use crate::HAND;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use magic_vocabulary::terms;

pub fn pay_cast_cost_parts(
    payment: &mut stack::CostPayment<'_, '_>,
    commands: &mut Commands,
    object: Entity,
    player: players::PlayerId,
    paid_parts: &stack::UnpaidCastCostParts,
    cause: rules::EventId,
) {
    commands.entity(object).remove::<stack::UnpaidCastCostParts>();
    let mut chosen = paid_parts.chosen.iter();
    for entry in &paid_parts.parts {
        let part = &entry.part;
        let count = usize::try_from(part.count()).unwrap_or(usize::MAX);
        let part_cards: Vec<Entity> = chosen.by_ref().take(count).copied().collect();
        match part {
            terms::CostPart::Exile { .. } => {
                if let Some(exile) = payment.zones.find(EXILE, None) {
                    for card in part_cards {
                        if let Ok(in_zone) = payment.in_zones.get(card) {
                            payment.announcer.zone_moves.write(Attempt(events::MoveToZone {
                                exiled_by: None,
                                object: card,
                                from: Some(**in_zone),
                                to: exile,
                                cause,
                                counters: Vec::new(),
                                is_entering_tapped: false,
                                enters_face: None,
                                library_position: None,
                                then: None,
                            }));
                        }
                    }
                }
            }
            terms::CostPart::Discard { .. } => {
                if !part_cards.is_empty() {
                    payment.announcer.discards.write(Attempt(events::Discard {
                        cards: part_cards,
                        cause,
                    }));
                }
            }
            terms::CostPart::Tap { .. }
            | terms::CostPart::Permanent(_)
            | terms::CostPart::SelfCost(_)
            | terms::CostPart::TapOthers(_)
            | terms::CostPart::ExileMaterials(_) => {}
            terms::CostPart::ChooseOpponent { .. } => {
                if let Some(chosen) = part_cards.first() {
                    commands
                        .entity(object)
                        .insert(stack::GiftPromisedTo(players::PlayerId(*chosen)));
                }
            }
            terms::CostPart::ReturnToHand { .. } => {
                for card in part_cards {
                    let owner = payment
                        .chosen_returned
                        .get(card)
                        .ok()
                        .and_then(|(_controller, owner, _attacking, _blocked)| owner.copied());
                    if let (Ok(in_zone), Some(cards::Owner(_)), Some(hand)) = (
                        payment.in_zones.get(card),
                        owner,
                        owner.and_then(|cards::Owner(owner)| payment.zones.find(HAND, Some(owner))),
                    ) {
                        payment.announcer.zone_moves.write(Attempt(events::MoveToZone {
                            exiled_by: None,
                            object: card,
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
            }
            terms::CostPart::Sacrifice { .. } => {
                payment.announcer.sacrifices.write_batch(part_cards.into_iter().map(|permanent| {
                    Attempt(events::Sacrifice {
                        permanent,
                        cause,
                        player,
                        source: object,
                    })
                }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::pay_cast_cost_parts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield_tapped([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let object = *bears;
        let paid_parts = stack::UnpaidCastCostParts {
            parts: vec![stack::UnpaidCastCostPart {
                part: terms::CostPart::tap_up_to(1, magic_vocabulary::card_text::creature()),
                origin: stack::CastCostOrigin::Alternative,
                cost: Some((terms::KeywordId("702.180a/harmonize"), 0)),
            }],
            chosen: vec![object],
        };
        game.app
            .world_mut()
            .run_system_once(
                move |mut payment: stack::CostPayment<'_, '_>, mut commands: Commands| {
                    pay_cast_cost_parts(
                        &mut payment,
                        &mut commands,
                        object,
                        p1.id,
                        &paid_parts,
                        rules::EventId("601.2h/pay"),
                    );
                },
            )
            .unwrap();
        assert!(
            game.has::<cards::Tapped>(object),
            "702.180a: the creature was tapped when picked for the cost; paying does not tap it again"
        );
        Ok(())
    }
}
