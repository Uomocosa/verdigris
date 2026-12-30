use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_attach_effect<E: Event>(
    _performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    context: &rules::EffectContext<'_, E>,
    object: Option<Entity>,
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    let (Some(object), Some(target)) = (object, context.chosen_target) else {
        return Vec::new();
    };
    if !matches!(kind, terms::EffectKind::Attach) {
        return Vec::new();
    }
    vec![rules::EffectOutput::Event(rules::AnyEvent::Attach(
        events::Attach {
            object,
            target,
            cause,
        },
    ))]
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::perform_attach_effect;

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
                let mut context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                context.chosen_target = Some(Entity::from_raw_u32(1).unwrap());
                let outputs = perform_attach_effect(
                    &rules::EffectPerformer,
                    &terms::EffectKind::Attach,
                    &context,
                    Some(Entity::PLACEHOLDER),
                    rules::EventId("608.2/resolve"),
                );
                assert_eq!(outputs.len(), 1);
            })
            .unwrap();
    }
}
