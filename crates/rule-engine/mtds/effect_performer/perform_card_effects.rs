use bevy::prelude::Entity;

use crate::actions;
use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_card_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    permanent_target: Option<Entity>,
    may: Option<terms::Subject>,
    cause: rules::EventId,
    amount: impl Fn(terms::Amount) -> u32,
    then: Option<&magic_vocabulary::logic::Effect>,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::PutCounters { .. }
        | terms::EffectKind::RemoveCounters { .. }
        | terms::EffectKind::MoveCounters { .. } => {
            outputs.extend(performer.perform_counter_effects(
                kind,
                context,
                affected,
                permanent_target,
                cause,
                amount,
            ));
        }
        terms::EffectKind::CastWithoutPaying
        | terms::EffectKind::CastForAlternativeCost(_)
        | terms::EffectKind::BecomeDesignation(_)
        | terms::EffectKind::LinkObjects { .. }
        | terms::EffectKind::Pair { .. } => {
            outputs.extend(performer.perform_permanent_effects(
                kind,
                context,
                permanent_target,
                cause,
            ));
        }
        terms::EffectKind::Discard(count) => {
            for player in affected {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::RequestDiscard(
                    actions::DiscardRequest {
                        player: *player,
                        count: amount(count.clone()),
                        cause,
                        spell: performer.spell_of(context),
                    },
                )));
            }
        }
        terms::EffectKind::Search { .. } => {
            outputs.extend(performer.search_outputs(context, affected, kind, cause, amount));
        }
        terms::EffectKind::Shuffle { .. } | terms::EffectKind::ShuffleObjects { .. } => outputs
            .extend(performer.perform_shuffle_effects(context, affected, permanent_target, kind)),
        terms::EffectKind::Sacrifice { count, filter } => {
            let controller_only = [context.controller];
            let affected = if affected.is_empty() {
                &controller_only[..]
            } else {
                affected
            };
            for player in affected {
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::RequestSacrifice(events::sacrifice::SacrificeRequest {
                        player: *player,
                        count: amount(count.clone()),
                        cause,
                        source: context.source,
                        filter: filter.clone(),
                    }),
                ));
            }
        }
        terms::EffectKind::Choose { .. } => {
            outputs.extend(
                performer.perform_choose_effect(kind, context, affected, may, cause, amount, then),
            );
        }
        terms::EffectKind::SacrificeObject => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Sacrifice(
                    events::Sacrifice {
                        permanent,
                        cause,
                        player: context.controller,
                        source: context.source,
                    },
                )));
            }
        }
        terms::EffectKind::Reveal(_)
        | terms::EffectKind::SacrificeObjects(_)
        | terms::EffectKind::ExileObjects(_)
        | terms::EffectKind::CastObjects(_)
        | terms::EffectKind::PutObjects { .. }
        | terms::EffectKind::BecomeAttacking { .. } => {
            outputs.extend(performer.perform_reference_effects(kind, context, cause, then));
        }
        terms::EffectKind::CreateDelayedTrigger(ability) => {
            outputs.push(rules::EffectOutput::CreateDelayedTrigger {
                source: context.delayed_trigger_source(),
                controller: context.controller,
                ability: ability.clone(),
                created: context.created.clone(),
            });
        }
        _ => {}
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

    use super::perform_card_effects;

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
                let outputs = perform_card_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Discard(terms::Amount::Fixed(7)),
                    &context,
                    &[player],
                    None,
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
                    None,
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
