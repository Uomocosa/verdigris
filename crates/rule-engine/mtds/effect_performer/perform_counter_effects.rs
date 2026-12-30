use bevy::prelude::Entity;

use crate::BATTLEFIELD;
use crate::EXILE;
use crate::counters;
use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_counter_effects<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    affected: &[players::PlayerId],
    recipient: Option<Entity>,
    cause: rules::EventId,
    amount: impl Fn(terms::Amount) -> u32,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    let is_put = matches!(kind, terms::EffectKind::PutCounters { .. });
    let answers = context.answers;
    let can_have_counters = |entity: Entity| {
        answers.entities.get(entity).is_ok_and(|found| found.get::<players::Player>().is_some())
            || answers.in_zone.get(entity).is_ok_and(|zone| {
                answers.zones.contains(BATTLEFIELD, **zone) || answers.zones.contains(EXILE, **zone)
            })
    };
    match kind {
        terms::EffectKind::PutCounters {
            kind,
            amount: count,
        }
        | terms::EffectKind::RemoveCounters {
            kind,
            amount: count,
        } => {
            let mut seen = std::collections::HashSet::new();
            for target in affected.iter().map(|player| **player).chain(recipient).filter(|target| {
                if !can_have_counters(*target) {
                    bevy::log::trace!(target: "verdigris::122.1", recipient = ?*target, "counter effect skipped");
                }
                can_have_counters(*target) && seen.insert(*target)
            }) {
                let resolved = amount(count.clone());
                let event = if is_put {
                    rules::AnyEvent::PutCounters(events::PutCounters {
                        recipient: target,
                        kind: *kind,
                        amount: resolved,
                    })
                } else {
                    rules::AnyEvent::RemoveCounters(events::RemoveCounters {
                        recipient: target,
                        kind: *kind,
                        amount: resolved,
                        cause,
                    })
                };
                outputs.push(rules::EffectOutput::Event(event));
            }
        }
        terms::EffectKind::MoveCounters {
            kind,
            amount: count,
            from,
        } => {
            let Some((recipient, source)) = recipient.and_then(|recipient| {
                context
                    .answers
                    .resolve(*from, context.event)
                    .and_then(|found| found.entity())
                    .or_else(|| {
                        (*from == terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY))
                            .then_some(context.source)
                    })
                    .map(|source| (recipient, source))
            }) else {
                return outputs;
            };
            let available = context
                .answers
                .entities
                .get(source)
                .ok()
                .and_then(|found| found.get::<counters::Counters>())
                .map_or(0, |held| held.get(*kind));
            let moved = amount(count.clone());
            let can_move = source != recipient
                && available >= moved
                && can_have_counters(source)
                && can_have_counters(recipient);
            #[rustfmt::skip]
            bevy::log::trace!(target: "verdigris::122.5", ?source, ?recipient, kind = ?*kind, requested = moved, available, can_move, "move counter preflight");
            if can_move {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::RemoveCounters(
                    events::RemoveCounters {
                        recipient: source,
                        kind: *kind,
                        amount: moved,
                        cause,
                    },
                )));
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::PutCounters(
                    events::PutCounters {
                        recipient,
                        kind: *kind,
                        amount: moved,
                    },
                )));
            }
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

    use super::perform_counter_effects;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let event = events::Draw {
            drawn: Vec::new(),
            player: p1.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_counter_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::PutCounters {
                        kind: magic_vocabulary::PLUS_ONE_PLUS_ONE,
                        amount: terms::Amount::Fixed(1),
                    },
                    &context,
                    &[p1.id],
                    None,
                    rules::EventId("608.2/resolve"),
                    |amount| match amount {
                        terms::Amount::Fixed(fixed) => fixed,
                        _ => 0,
                    },
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
