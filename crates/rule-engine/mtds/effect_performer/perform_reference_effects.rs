use crate::events;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_reference_effects<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::SacrificeObjects(reference) => {
            let objects = if *reference == terms::ArgRef::Created {
                context.created.clone()
            } else {
                match context.answers.resolve(*reference, context.event) {
                    Some(rules::ArgValue::Entities(found)) => found,
                    Some(rules::ArgValue::Entity(found)) => vec![found],
                    Some(rules::ArgValue::ObjectOrPlayer(found)) => vec![found.entity()],
                    _ => Vec::new(),
                }
            };
            bevy::log::trace!(target: "verdigris::701.23", reference = ?reference, created = ?context.created, objects = ?objects, source = ?context.source, controller = ?context.controller, "sacrifice objects:");
            outputs.extend(objects.into_iter().map(|permanent| {
                rules::EffectOutput::Event(rules::AnyEvent::Sacrifice(events::Sacrifice {
                    permanent,
                    cause,
                    player: context.controller,
                    source: context.source,
                }))
            }));
        }
        terms::EffectKind::BecomeAttacking { objects, player } => {
            let tokens = if *objects == rules::ArgRef::Created {
                context.created.clone()
            } else {
                match context.answers.resolve(*objects, context.event) {
                    Some(rules::ArgValue::Entities(found)) => found,
                    Some(rules::ArgValue::Entity(found)) => vec![found],
                    Some(rules::ArgValue::ObjectOrPlayer(found)) => vec![found.entity()],
                    _ => Vec::new(),
                }
            };
            if let Some(player) =
                context.answers.resolve(*player, context.event).and_then(|value| value.player())
            {
                outputs.push(rules::EffectOutput::BecomeAttacking { tokens, player });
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

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::perform_reference_effects;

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
                let token = Entity::from_raw_u32(1).unwrap();
                let bound = context.with_created(vec![token]);
                let outputs = perform_reference_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::BecomeAttacking {
                        objects: rules::ArgRef::Created,
                        player: events::Draw::PLAYER.into(),
                    },
                    &bound,
                    rules::EventId("508.4/attacking"),
                );
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::BecomeAttacking {
                    tokens: found,
                    player: found_player,
                } = &outputs[0]
                else {
                    panic!("expected BecomeAttacking");
                };
                assert_eq!(found, &vec![token]);
                assert_eq!(*found_player, player);
            })
            .unwrap();
    }
}
