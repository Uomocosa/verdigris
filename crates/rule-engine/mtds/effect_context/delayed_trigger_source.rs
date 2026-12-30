use bevy::prelude::Entity;

use crate::BATTLEFIELD;
use crate::STACK;
use crate::events;
use crate::rules;
use crate::zones;
use magic_vocabulary::logic::event::Event;

pub fn delayed_trigger_source<E: Event>(context: &rules::EffectContext<'_, E>) -> Entity {
    let from_stack_to_battlefield = E::ID == events::MoveToZone::ID
        && context
            .event
            .arg(events::MoveToZone::FROM)
            .and_then(|value| value.entity())
            .is_some_and(|zone| context.answers.zones.contains(STACK, zone))
        && context
            .event
            .arg(events::MoveToZone::TO)
            .and_then(|value| value.entity())
            .is_some_and(|zone| context.answers.zones.contains(BATTLEFIELD, zone));
    match context.created.as_slice() {
        [created]
            if from_stack_to_battlefield
                && context
                    .answers
                    .entities
                    .get(context.source)
                    .ok()
                    .and_then(|found| found.get::<zones::LeftZone>())
                    .is_some_and(|left| **left == *created) =>
        {
            bevy::log::trace!(
                target: "verdigris::603.7",
                source = ?context.source,
                new_source = ?created,
                "400.7: delayed trigger source is the new object the spell became (the permanent this spell becomes, 702.109a); other creations keep the context source (603.7d/e)"
            );
            *created
        }
        _ => context.source,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;

    use super::delayed_trigger_source;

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
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(
                    delayed_trigger_source(&context),
                    context.source,
                    "no created object: the context source"
                );
                let token = Entity::from_raw_u32(1).unwrap();
                let bound = context.with_created(vec![token]);
                assert_eq!(
                    delayed_trigger_source(&bound),
                    context.source,
                    "a created object the source did not become: still the context source"
                );
            })
            .unwrap();
    }
}
