use crate::EXILE;
use crate::HAND;
use bevy::prelude::{Commands, Entity, Has, MessageWriter, Query, With, Without};

use crate::Attempt;
use crate::Did;
use crate::abilities;
use crate::actions;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("601.2h/pay");

type UntappedPermanents<'w, 's, 'controller, 'definition> = Query<
    'w,
    's,
    (
        &'controller cards::Controller,
        &'definition cards::CardDefinition,
    ),
    (With<cards::OnBattlefield>, Without<cards::Tapped>),
>;

type PayingObject<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static stack::UnpaidCost,
        &'static cards::Controller,
        Option<&'static cards::Owner>,
        Option<&'static cards::CardDefinition>,
        Option<&'static stack::AbilityOnStack>,
        Option<&'static stack::CastFromZone>,
        Has<cards::Token>,
    ),
>;

/// 601.2h The player pays the total cost. First, they pay all costs that don’t involve random
/// elements or moving objects from the library to a public zone, in any order. Then they pay all
/// remaining costs in any order. Partial payments are not allowed. Unpayable costs can’t be paid.
///
/// # Notes
///
/// An activated ability's self cost is paid here: discarding the source card is announced as a
/// `Discard` event, so the card reaches its owner's graveyard before the ability resolves. Exiling
/// the source card (702.97a scavenge) is announced as a `MoveToZone` move to the exile zone
/// (701.13a), so the card leaves last known information for the resolving ability (608.2h, 113.7a).
///
/// 701.20a If the cost to activate an ability includes revealing a card, the card remains revealed
/// from the time the ability is announced until the time it leaves the stack. 701.20b Revealing a
/// card doesn't cause it to leave the zone it's in. There is no hidden information to update yet,
/// so this payment only logs; 702.57b's "plays with that card revealed" is not modelled.
///
/// A successful payment is when an activated ability has been activated (602.2), so `Did<Activate>`
/// is written here, not when 602.2a announced it: a later counter does not undo the activation
/// (602.5b), but an activation whose costs can't be paid never happened (601.2h, 602.2). Mana
/// abilities are paid by 605.3a instead and leave no row, so 702.177b's "begun to activate" is not
/// modelled: "An effect may allow you to take an action as long as you haven’t activated an exhaust
/// ability this turn. Such an effect allows that action only if you haven’t begun to activate an
/// exhaust ability this turn." No card here asks that question yet.
pub fn r601_2h_pay(
    mut rejected: MessageWriter<actions::Rejected>,
    mut discards: MessageWriter<Attempt<events::Discard>>,
    mut zone_moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_activations: MessageWriter<Did<events::Activate>>,
    mut commands: Commands,
    cards: PayingObject<'_, '_>,
    mut pools: Query<&mut cards::ManaPool>,
    untapped_permanents: UntappedPermanents<'_, '_, '_, '_>,
    in_zones: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
) {
    for (object, unpaid, controller, owner, definition, ability, cast_from, has_token) in
        cards.iter()
    {
        let Ok(mut pool) = pools.get_mut(***controller) else {
            continue;
        };
        if pool.pay(unpaid.mana) {
            commands.entity(object).remove::<stack::UnpaidCost>().remove::<stack::CastingStage>();
            if let Some(ability) = ability {
                match unpaid.self_cost {
                    Some(abilities::SelfCost::Discard) => {
                        discards.write(Attempt(events::Discard {
                            cards: vec![ability.source],
                            cause: CAUSE,
                        }));
                    }
                    Some(abilities::SelfCost::Exile) => {
                        if let (Ok(in_zone), Some(exile)) =
                            (in_zones.get(ability.source), zones.find(EXILE, None))
                        {
                            zone_moves.write(Attempt(events::MoveToZone {
                                object: ability.source,
                                from: Some(**in_zone),
                                to: exile,
                                cause: CAUSE,
                                counters: Vec::new(),
                                is_entering_tapped: false,
                                then: None,
                            }));
                        }
                    }
                    Some(abilities::SelfCost::Reveal) => {
                        bevy::log::debug!(target: "verdigris::701.20a", source = ?ability.source, "revealed as a cost");
                    }
                    None => {}
                }
            }
            if let Some(activation) = ability.and_then(|ability| ability.activation) {
                did_activations.write(Did(activation));
            }
            continue;
        }
        let does_controller_have_an_untapped_permanent_with_a_mana_ability =
            untapped_permanents.iter().any(|(permanent_controller, permanent)| {
                **permanent_controller == **controller && permanent.has_mana_ability()
            });
        if does_controller_have_an_untapped_permanent_with_a_mana_ability {
            continue;
        }
        if let Some(ability) = ability {
            commands.entity(object).despawn();
            if unpaid.permanent == Some(abilities::PermanentActivation::Untap) {
                commands.entity(ability.source).insert(cards::Tapped);
            }
            if unpaid.permanent == Some(abilities::PermanentActivation::Tap) {
                commands.entity(ability.source).remove::<cards::Tapped>();
            }
            rejected.write(actions::Rejected::CannotActivateAbility {
                permanent: ability.source,
            });
        } else if let (Some(owner), Some(definition)) = (owner, definition) {
            let destination = cast_from.map(|cast_from_zone| **cast_from_zone).or_else(|| {
                bevy::log::warn!(
                    target: "verdigris::732.1",
                    ?object,
                    "missing CastFromZone on illegally cast spell; falling back to hand"
                );
                zones.find(HAND, Some(**owner))
            });
            if let Some(destination) = destination {
                let moved = zones::move_object(
                    &mut commands,
                    object,
                    definition.clone(),
                    *owner,
                    has_token.then_some(cards::Token),
                    destination,
                );
                rejected.write(actions::Rejected::CannotPay { spell: moved });
            } else {
                rejected.write(actions::Rejected::CannotPay { spell: object });
            }
        } else {
            rejected.write(actions::Rejected::CannotPay { spell: object });
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn pays_the_cost_and_casts_the_spell() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        assert!(game.last_rejection().is_none());
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn cannot_cast_without_mana() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let err = game.play([p1.cast(bolt).targeting(p2)]).unwrap_err();
        let [bolt_back] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: bolt_back.into()
            })
        );
        assert!(game.moved(bolt).to(HAND).of(p1));
        Ok(())
    }
}
