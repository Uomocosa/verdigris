use bevy::prelude::Entity;

use crate::BATTLEFIELD;
use crate::events;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_status_effects<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let answers = context.answers;
    let mut outputs = Vec::new();
    let matching = |filter: &vocabulary::logic::Filter| {
        answers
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
            .collect::<Vec<Entity>>()
    };
    match kind {
        terms::EffectKind::Tap => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Tap(
                    events::Tap { permanent, cause },
                )));
            }
        }
        terms::EffectKind::PhaseOut => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::PhaseOut(
                    events::PhaseOut { permanent, cause },
                )));
            }
        }
        terms::EffectKind::PhaseIn => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::PhaseIn(
                    events::PhaseIn { permanent, cause },
                )));
            }
        }
        terms::EffectKind::PhaseOutAll(filter) => {
            for permanent in matching(filter) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::PhaseOut(
                    events::PhaseOut { permanent, cause },
                )));
            }
        }
        terms::EffectKind::PhaseInAll(filter) => {
            for permanent in matching(filter) {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::PhaseIn(
                    events::PhaseIn { permanent, cause },
                )));
            }
        }
        terms::EffectKind::Transform => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Transform(
                    events::Transform { permanent, cause },
                )));
            }
        }
        terms::EffectKind::Convert => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::Convert(
                    events::Convert { permanent, cause },
                )));
            }
        }
        terms::EffectKind::TurnFaceDown(listed) => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::TurnFaceDown(
                    events::TurnFaceDown {
                        permanent,
                        characteristics: listed.clone(),
                        cause,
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
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::CYBERMAN;
    use vocabulary::terms;

    use super::perform_status_effects;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let player = p1.id;
        game.tick();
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
                let outputs = perform_status_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::PhaseOut,
                    &context,
                    Some(Entity::from(bears)),
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::PhaseOut(phased)) = &outputs[0]
                else {
                    panic!("expected a phase-out output");
                };
                assert_eq!(phased.permanent, Entity::from(bears));
                let outputs = perform_status_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::PhaseOutAll(vocabulary::card_text::creature()),
                    &context,
                    None,
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
                let listed = terms::FaceDownCharacteristics::default()
                    .artifact()
                    .subtype(CYBERMAN)
                    .pt(terms::PowerToughness {
                        power: 2,
                        toughness: 2,
                    });
                let outputs = perform_status_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::TurnFaceDown(listed.clone()),
                    &context,
                    Some(Entity::from(bears)),
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::TurnFaceDown(turned)) = &outputs[0]
                else {
                    panic!("expected a turn-face-down output");
                };
                assert_eq!(turned.permanent, Entity::from(bears));
                assert_eq!(turned.characteristics, listed);
                assert_eq!(turned.cause, rules::EventId("608.2/resolve"));
                for (kind, expected) in [
                    (terms::EffectKind::Transform, "transform"),
                    (terms::EffectKind::Convert, "convert"),
                ] {
                    let outputs = perform_status_effects(
                        &rules::EffectPerformer,
                        &kind,
                        &context,
                        Some(Entity::from(bears)),
                        rules::EventId("608.2/resolve"),
                    );
                    assert_eq!(outputs.len(), 1, "{expected}");
                    let turned_over = match &outputs[0] {
                        rules::EffectOutput::Event(rules::AnyEvent::Transform(event)) => {
                            assert_eq!(expected, "transform");
                            event.permanent
                        }
                        rules::EffectOutput::Event(rules::AnyEvent::Convert(event)) => {
                            assert_eq!(expected, "convert");
                            event.permanent
                        }
                        _ => panic!("expected a {expected} output"),
                    };
                    assert_eq!(turned_over, Entity::from(bears));
                }
            })
            .unwrap();
        Ok(())
    }
}
