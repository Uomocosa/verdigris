use crate::events;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_reference_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    cause: rules::EventId,
    then: Option<&vocabulary::logic::Effect>,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::SacrificeObjects(reference) => {
            let objects = performer.referenced_objects(context, reference);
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
        terms::EffectKind::ExileObjects(reference) => {
            outputs.extend(performer.exile_objects(context, reference, cause, then));
        }
        terms::EffectKind::CastObjects(reference) => {
            outputs.extend(performer.cast_objects(context, reference, cause));
        }
        terms::EffectKind::PutObjects {
            objects,
            zone,
            random_order,
        } => {
            let found = performer.referenced_objects(context, objects);
            bevy::log::trace!(
                target: "verdigris::401.4",
                reference = ?objects,
                zone = ?zone,
                random_order = random_order,
                objects = ?found,
                created = ?context.created,
                "401.4: performing a put of the named objects"
            );
            if *random_order {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::PutOnBottom(
                    events::PutOnBottom {
                        player: context.controller,
                        cause,
                        source: context.source,
                        zone: *zone,
                        objects: found,
                        random_order: true,
                    },
                )));
            } else {
                let mut each = context.clone();
                each.chosen_target = None;
                for object in found {
                    outputs.extend(performer.move_to_zone(
                        &each,
                        Some(object),
                        zone,
                        &[],
                        None,
                        false,
                        None,
                        cause,
                        None,
                    ));
                }
            }
        }
        terms::EffectKind::BecomeAttacking { objects, player } => {
            let tokens = performer.referenced_objects(context, objects);
            if *player == rules::ArgRef::OtherOpponents {
                for (token, opponent) in tokens.into_iter().zip(performer.other_opponents(context))
                {
                    outputs.push(rules::EffectOutput::BecomeAttacking {
                        tokens: vec![token],
                        player: opponent,
                    });
                }
            } else if let Some(player) = context
                .answers
                .resolve(*player, context.event)
                .and_then(|value| value.player())
                .or_else(|| {
                    (*player == terms::ArgRef::EachPlayer)
                        .then(|| context.players.first().copied())
                        .flatten()
                })
            {
                outputs.push(rules::EffectOutput::BecomeAttacking { tokens, player });
            }
        }
        terms::EffectKind::Reveal(reference) => {
            outputs.extend(performer.reveal_objects(context, reference, cause));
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
            drawn: Vec::new(),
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
                    None,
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
