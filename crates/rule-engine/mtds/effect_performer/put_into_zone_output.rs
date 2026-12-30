use bevy::prelude::Entity;

use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn put_into_zone_output<E: Event>(
    performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    permanent_target: Option<Entity>,
    kind: &terms::EffectKind,
    cause: rules::EventId,
    then: Option<&logic::Effect>,
) -> Option<rules::EffectOutput> {
    let terms::EffectKind::PutIntoZone {
        zone,
        counters,
        from,
        tapped,
        enters_face,
        library_position,
    } = kind
    else {
        return None;
    };
    let output = performer.move_to_zone(
        context,
        permanent_target,
        zone,
        counters,
        from.as_ref(),
        *tapped,
        *enters_face,
        cause,
        then,
    )?;
    match output {
        rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(mut moved)) => {
            moved.library_position = *library_position;
            Some(rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(
                moved,
            )))
        }
        other => Some(other),
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::put_into_zone_output;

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
                let kind = terms::EffectKind::PutIntoZone {
                    zone: terms::Zone::Exile,
                    counters: Vec::new(),
                    from: None,
                    tapped: false,
                    enters_face: None,
                    library_position: Some(terms::LibraryPosition::Top),
                };
                let output = put_into_zone_output(
                    &rules::EffectPerformer,
                    &context,
                    Some(Entity::from_raw_u32(1).unwrap()),
                    &kind,
                    rules::EventId("608.2/resolve"),
                    None,
                );
                assert!(output.is_none(), "an object outside the game moves nowhere");
            })
            .unwrap();
    }
}
