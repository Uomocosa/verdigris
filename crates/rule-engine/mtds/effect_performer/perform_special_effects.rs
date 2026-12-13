use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::rules;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform_special_effects<E: Event>(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    cause: rules::EventId,
    then: Option<&logic::Effect>,
) -> Vec<rules::EffectOutput> {
    let mut outputs = Vec::new();
    match kind {
        terms::EffectKind::CreateTokens { count, definition } => {
            outputs.push(rules::EffectOutput::CreateTokens {
                count: performer.resolve_amount(count, context),
                definition: *definition,
                owner: context.controller,
                then: then.map(|effect| Box::new(effect.clone())),
            });
        }
        terms::EffectKind::PutIntoZone {
            zone,
            counters,
            from,
        } => {
            if let Some(object) = context.chosen_target.or(permanent_target) {
                let Some(owner) = context
                    .answers
                    .entities
                    .get(object)
                    .ok()
                    .and_then(|entity| entity.get::<cards::Owner>())
                    .map(|owner| **owner)
                else {
                    return outputs;
                };
                let Some(from_entity) =
                    context.answers.in_zone.get(object).ok().map(|in_zone| **in_zone)
                else {
                    return outputs;
                };
                if let Some(name) = from
                    && !context.answers.zones.contains(*name, from_entity)
                {
                    return outputs;
                }
                let Some(to_entity) = (match *zone {
                    terms::Zone::Battlefield { .. } => {
                        context.answers.zones.find(terms::ZoneName::Battlefield, Some(owner))
                    }
                    _ => context.answers.zone_entity(*zone, context.event, owner),
                }) else {
                    return outputs;
                };
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(
                    events::MoveToZone {
                        object,
                        from: Some(from_entity),
                        to: to_entity,
                        cause,
                        counters: counters.clone(),
                        is_entering_tapped: false,
                        then: then.map(|follow_up| Box::new(follow_up.clone())),
                    },
                )));
            }
        }
        terms::EffectKind::RegenerationApplied => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::RegenerationApplied(events::RegenerationApplied {
                        permanent,
                        cause,
                    }),
                ));
            }
        }
        terms::EffectKind::RemoveAllDamage => {
            if let Some(permanent) = permanent_target {
                outputs.push(rules::EffectOutput::Event(rules::AnyEvent::RemoveDamage(
                    events::RemoveDamage { permanent, cause },
                )));
            }
        }
        terms::EffectKind::BeginTheGameOnTheBattlefield => {
            if let Some(card) = permanent_target.or(Some(context.source)) {
                outputs.push(rules::EffectOutput::Event(
                    rules::AnyEvent::BeginTheGameOnTheBattlefield(
                        events::BeginTheGameOnTheBattlefield { card },
                    ),
                ));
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

    use super::perform_special_effects;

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
                let outputs = perform_special_effects(
                    &rules::EffectPerformer,
                    &terms::EffectKind::BeginTheGameOnTheBattlefield,
                    &context,
                    None,
                    rules::EventId("608.2/resolve"),
                    None,
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
