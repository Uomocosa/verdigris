use bevy::prelude::Entity;

use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn referenced_objects<E: Event>(
    _performer: &rules::EffectPerformer,
    context: &rules::EffectContext<'_, E>,
    reference: &terms::ArgRef,
) -> Vec<Entity> {
    if *reference == terms::ArgRef::Created {
        context.created.clone()
    } else if *reference == terms::ArgRef::LookedOne {
        context.created.first().map_or_else(Vec::new, |picked| vec![*picked])
    } else if *reference == terms::ArgRef::LookedRest {
        context.created.get(1..).map_or_else(Vec::new, <[Entity]>::to_vec)
    } else if *reference == terms::ArgRef::ExiledLast {
        context.created.last().map_or_else(Vec::new, |last| vec![*last])
    } else if matches!(
        *reference,
        terms::ArgRef::ExiledNotCast
            | terms::ArgRef::RevealedChosen
            | terms::ArgRef::RevealedNotCast
    ) {
        context.created.clone()
    } else {
        match context.answers.resolve(*reference, context.event) {
            Some(rules::ArgValue::Entities(found)) => found,
            Some(rules::ArgValue::Entity(found)) => vec![found],
            Some(rules::ArgValue::ObjectOrPlayer(found)) => vec![found.entity()],
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::terms;

    use super::referenced_objects;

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
                let found =
                    referenced_objects(&rules::EffectPerformer, &bound, &terms::ArgRef::Created);
                assert_eq!(found, vec![token]);
                let found = referenced_objects(
                    &rules::EffectPerformer,
                    &bound,
                    &terms::ArgRef::Entity(token),
                );
                assert_eq!(found, vec![token]);
            })
            .unwrap();
    }
}
