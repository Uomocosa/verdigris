use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::rules;
use crate::{BATTLEFIELD, STACK};
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_destruction_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    named_subject: rules::NamedSubject,
    names_unresolved_top_card: bool,
    cause: rules::EventId,
    then: Option<&vocabulary::logic::Effect>,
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
            let fallback =
                (!named_subject.is_named() && !names_unresolved_top_card).then_some(context.source);
            let target = named_subject.resolve(permanent_target, context.chosen_target, fallback);
            if let Some(target) = target {
                let Some(owner) = context
                    .answers
                    .entities
                    .get(target)
                    .ok()
                    .and_then(|entity| entity.get::<cards::Owner>())
                    .map(|owner| **owner)
                else {
                    return outputs;
                };
                let Some(from_entity) =
                    context.answers.in_zone.get(target).ok().map(|in_zone| **in_zone)
                else {
                    return outputs;
                };
                let Some(to_entity) =
                    context.answers.zone_entity(terms::Zone::Exile, context.event, owner)
                else {
                    return outputs;
                };
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(
                    events::MoveToZone {
                        object: target,
                        from: Some(from_entity),
                        to: to_entity,
                        cause,
                        counters: Vec::new(),
                        is_entering_tapped: false,
                        enters_face: None,
                        then: then.map(|follow_up| {
                            Box::new(performer.bind_then_source(
                                follow_up,
                                context.source,
                                context.chosen_target,
                            ))
                        }),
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
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::perform_destruction_effects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let player = p1.id;
        let source = Entity::from(bears);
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
                let outputs = perform_destruction_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Exile,
                    &context,
                    Some(source),
                    rules::NamedSubject::Unnamed,
                    false,
                    rules::EventId("608.2/resolve"),
                    None,
                );
                assert_eq!(outputs.len(), 1);
                let follow_up = vocabulary::card_text::draw(1);
                let outputs = perform_destruction_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Exile,
                    &context,
                    Some(source),
                    rules::NamedSubject::Unnamed,
                    false,
                    rules::EventId("702.185a/warp"),
                    Some(&follow_up),
                );
                let rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(moved)) = &outputs[0]
                else {
                    panic!("exile announces a move");
                };
                assert_eq!(moved.then.as_deref(), Some(&follow_up));
            })
            .unwrap();
        Ok(())
    }
}
