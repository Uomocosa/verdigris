use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::rules;
use crate::zones;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn move_to_zone<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    zone: &terms::Zone,
    counters: &[terms::CounterAmount],
    from: Option<&terms::ZoneName>,
    tapped: bool,
    enters_face: Option<terms::Face>,
    cause: rules::EventId,
    then: Option<&logic::Effect>,
) -> Option<rules::EffectOutput> {
    let mut object = context.chosen_target.or(permanent_target)?;
    if let Some(name) = from {
        let named_in_from = context
            .answers
            .in_zone
            .get(object)
            .is_ok_and(|in_zone| context.answers.zones.contains(*name, **in_zone));
        if !named_in_from {
            bevy::log::trace!(
                target: "verdigris::603.7c",
                named = ?object,
                from = ?name,
                "400.7/603.7c: the object the effect names is no longer in the zone it is expected to be in (it left and returned as a new object, or left), so a put stating .from(..) does not follow it to its new existence; effects with no .from(..) may still find the new object (400.7j)"
            );
            return None;
        }
    }
    while let Some(next) = context
        .answers
        .entities
        .get(object)
        .ok()
        .and_then(|entity| entity.get::<zones::LeftZone>())
        .map(|left| **left)
    {
        object = next;
    }
    let owner = context
        .answers
        .entities
        .get(object)
        .ok()
        .and_then(|entity| entity.get::<cards::Owner>())
        .map(|owner| **owner)?;
    let from_entity = context.answers.in_zone.get(object).ok().map(|in_zone| **in_zone)?;
    if let Some(name) = from
        && !context.answers.zones.contains(*name, from_entity)
    {
        return None;
    }
    let to_entity = (match *zone {
        terms::Zone::Battlefield { .. } => {
            context.answers.zones.find(terms::ZoneName::Battlefield, Some(owner))
        }
        _ => context.answers.zone_entity(*zone, context.event, owner),
    })?;
    Some(rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(
        events::MoveToZone {
            exiled_by: None,
            object,
            from: Some(from_entity),
            to: to_entity,
            cause,
            counters: counters.to_owned(),
            is_entering_tapped: tapped,
            enters_face,
            library_position: None,
            then: then.map(|follow_up| {
                Box::new(performer.bind_then_source(
                    follow_up,
                    context.source,
                    context.chosen_target,
                ))
            }),
        },
    )))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::move_to_zone;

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
                let output = move_to_zone(
                    &rules::EffectPerformer,
                    &context,
                    Some(Entity::from_raw_u32(1).unwrap()),
                    &terms::Zone::Exile,
                    &[],
                    None,
                    false,
                    None,
                    rules::EventId("608.2/resolve"),
                    None,
                );
                assert!(output.is_none());
            })
            .unwrap();
    }
}
