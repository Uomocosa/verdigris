use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use crate::{cards, players, stack};
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_damage_effect<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    object: Option<Entity>,
    cause: rules::EventId,
    amount: impl Fn(terms::Amount) -> u32,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    if let terms::EffectKind::Damage(to_deal) = kind
        && let Some(recipient) = context.chosen_target.or(object)
        && context.answers.entities.get(recipient).is_ok_and(|entity| {
            entity.get::<players::Life>().is_some()
                || entity.get::<cards::CardDefinition>().is_some()
                || entity.get::<stack::AbilityOnStack>().is_some()
        })
    {
        outputs.push(rules::EffectOutput::Event(rules::AnyEvent::DealDamage(
            events::DealDamage {
                source: context.source,
                recipient,
                amount: amount(to_deal.clone()),
                cause,
            },
        )));
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::perform_damage_effect;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_damage_effect(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Damage(terms::Amount::Fixed(3)),
                    &context,
                    None,
                    rules::EventId("608.2/resolve"),
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        terms::Amount::SignedFixed(_)
                        | terms::Amount::FromArg(_)
                        | terms::Amount::Characteristic(_)
                        | terms::Amount::TappedCreaturePower
                        | terms::Amount::Count(_)
                        | terms::Amount::Minus(..)
                        | terms::Amount::Times(..)
                        | terms::Amount::PaidAdditionalCost { .. }
                        | terms::Amount::EnteringChoiceCount { .. }
                        | terms::Amount::Counters { .. }
                        | terms::Amount::ColorsOfManaSpent
                        | terms::Amount::HappenedCount { .. }
                        | terms::Amount::ChosenAsEntersCount
                        | terms::Amount::ChosenVariable(_)
                        | terms::Amount::PhyrexianLifePaid
                        | terms::Amount::LifeLostByPreviousEffect
                        | terms::Amount::OfPlayer(_)
                        | terms::Amount::EnteringCounters(_) => 0,
                    },
                );
                assert!(outputs.is_empty());
            })
            .unwrap();
    }
}
