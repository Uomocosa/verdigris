use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use crate::{BATTLEFIELD, STACK};
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_destruction_effects<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let answers = context.answers;
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::Destroy => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Destroy(
                    events::Destroy { permanent, cause },
                )));
            }
        }
        terms::EffectKind::Regenerate => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Regenerate(
                    events::Regenerate { permanent, cause },
                )));
            }
        }
        terms::EffectKind::Exile => {
            if let Some(target) =
                context.chosen_target.or(permanent_target).or(Some(context.source))
            {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Exile(
                    events::Exile {
                        object: target,
                        cause,
                    },
                )));
            }
        }
        terms::EffectKind::Counter => {
            if let Some(target) = context.chosen_target.or(permanent_target) {
                let on_stack = answers
                    .in_zone
                    .get(target)
                    .is_ok_and(|zone| answers.zones.contains(STACK, **zone));
                if on_stack {
                    outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Counter(
                        events::Counter {
                            spell: target,
                            cause,
                        },
                    )));
                }
            }
        }
        terms::EffectKind::DestroyAll(filter) => {
            let permanents: Vec<Entity> = answers
                .entities
                .iter()
                .filter(|entity| {
                    answers
                        .in_zone
                        .get(entity.id())
                        .is_ok_and(|zone| answers.zones.contains(BATTLEFIELD, **zone))
                        && answers.eval(filter, context.event, Some(entity.id()))
                })
                .map(|entity| entity.id())
                .collect();
            for permanent in permanents {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Destroy(
                    events::Destroy { permanent, cause },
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
    use vocabulary::terms;

    use super::perform_destruction_effects;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform_destruction_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Exile,
                    &context,
                    None,
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
