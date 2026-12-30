use crate::HAND;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query};

use crate::Did;
use crate::abilities;
use crate::actions;
use crate::cards;
use crate::events;
use crate::stack;
use crate::zones;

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
        Option<&'static stack::UnpaidCastCostParts>,
        Option<&'static stack::UnpaidPaymentChoices>,
        Has<cards::Token>,
        Option<&'static stack::CastingStage>,
        Option<&'static stack::TapOthersChosen>,
        Option<&'static stack::CastDuringResolutionOutcome>,
        Option<&'static stack::ReturnedChosen>,
        Option<&'static stack::ExiledMaterialsChosen>,
    ),
>;

const fn waiting_for_another_choice(stage: Option<&stack::CastingStage>) -> bool {
    matches!(
        stage,
        Some(
            stack::CastingStage::AwaitingPaymentChoice
                | stack::CastingStage::AwaitingTapOthersChoice
                | stack::CastingStage::AwaitingReturnChoice
                | stack::CastingStage::AwaitingMaterialsChoice
                | stack::CastingStage::AwaitingAssistChoice
                | stack::CastingStage::AwaitingAssistPayment
                | stack::CastingStage::AwaitingPhyrexianChoice
                | stack::CastingStage::AwaitingHybridChoice
        )
    )
}

fn untap_the_chosen_tap_cards(commands: &mut Commands, paid_parts: &stack::UnpaidCastCostParts) {
    let mut chosen = paid_parts.chosen.iter();
    for entry in &paid_parts.parts {
        let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
        for card in chosen.by_ref().take(count) {
            if matches!(entry.part, magic_vocabulary::terms::CostPart::Tap { .. }) {
                commands.entity(*card).remove::<cards::Tapped>();
            }
        }
    }
}

/// 601.2g If the total cost includes a mana payment, the player then has a chance to activate
/// mana abilities (see rule 605, “Mana Abilities”). Mana abilities must be activated before
/// costs are paid.
///
/// # Notes
///
/// This rule gives the player that chance; paying the total cost is 601.2h. A mana
/// activation found here therefore pays through the same `pay_total_cost` helper as
/// 601.2h (`mtds/cost_payment`): the mana and any non-mana parts of the total cost
/// together, never the mana alone.
pub fn r601_2g_mana_abilities(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut commands: Commands,
    paying: PayingObject<'_, '_>,
    mut payer: stack::CostPayment<'_, '_>,
    zones: zones::ZoneLookup,
) {
    for action in actions.read() {
        let is_mana_activation =
            matches!(&action.action, actions::Action::ActivateManaAbility { .. });
        if !is_mana_activation && !matches!(&action.action, actions::Action::PassPriority) {
            continue;
        }
        for (
            object,
            unpaid,
            controller,
            owner,
            definition,
            ability,
            cast_from,
            paid_parts,
            payment_choices,
            has_token,
            stage,
            tap_others,
            outcome,
            returned,
            materials,
        ) in paying.iter()
        {
            if waiting_for_another_choice(stage) {
                continue;
            }
            if **controller != action.player {
                continue;
            }
            if is_mana_activation {
                payer.pay_total_cost(
                    &mut commands,
                    object,
                    unpaid,
                    action.player,
                    ability,
                    paid_parts,
                    tap_others,
                    returned,
                    materials,
                );
            } else if let Some(ability) = ability {
                reject_ability_activation(&mut commands, object, unpaid, ability, &mut rejected);
            } else if let (Some(owner), Some(definition)) = (owner, definition) {
                let destination = cast_from.map(|cast_from_zone| **cast_from_zone).or_else(|| {
                    bevy::log::warn!(
                        target: "verdigris::732.1",
                        ?object,
                        "missing CastFromZone on illegally cast spell; falling back to hand"
                    );
                    zones.find(HAND, Some(**owner))
                });
                for tapped_card in payment_choices.map_or(&[][..], |choices| &choices.tapped) {
                    commands.entity(*tapped_card).remove::<cards::Tapped>();
                }
                if let Some(outcome) = outcome {
                    commands.write_message(Did(events::CastDuringResolution {
                        card: outcome.card,
                        player: outcome.player,
                        cause: outcome.cause,
                        source: outcome.source,
                        from: outcome.from,
                        payment: outcome.payment.clone(),
                        cast: false,
                        agreed: false,
                    }));
                }
                if let Some(paid_parts) = paid_parts {
                    untap_the_chosen_tap_cards(&mut commands, paid_parts);
                }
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
}

fn reject_ability_activation(
    commands: &mut Commands,
    object: Entity,
    unpaid: &stack::UnpaidCost,
    ability: &stack::AbilityOnStack,
    rejected: &mut MessageWriter<actions::Rejected>,
) {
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
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn a_land_can_be_tapped_for_mana_while_casting_a_creature() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([GRIZZLY_BEARS]).mana_pool(mana![1]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

        game.play([p1.cast(bears).activate_ability(forest.ability())])?;

        assert!(game.stack().has(GRIZZLY_BEARS));
        assert!(game.is_tapped(forest));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn passing_priority_without_paying_abandons_the_cast() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([GRIZZLY_BEARS]).mana_pool(mana![1]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(bears)])?;
        let err = game.play([p1.pass_priority()]).unwrap_err();
        let [bears_back] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: bears_back.into()
            })
        );
        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(!game.card(bears).is_on_the_stack());
        assert_eq!(game.mana_pool(p1), mana![1]);
        Ok(())
    }
}
