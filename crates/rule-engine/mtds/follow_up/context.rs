use bevy::prelude::Entity;

use crate::players;
use crate::rules;
use vocabulary::logic::event::Event;

pub fn context<'a, E: Event>(
    follow_up: &rules::FollowUp,
    event: &'a E,
    answers: &'a rules::Rules<'a, 'a>,
) -> rules::EffectContext<'a, E> {
    let mut context = rules::EffectContext::for_event(event, answers, &[], &[]);
    context.source = follow_up.source;
    context.pair = follow_up.pair;
    context.battlefield_target = follow_up.battlefield_target;
    context.agreed = follow_up.is_agreed;
    if !follow_up.replaces_controller_only_if_placeholder
        || context.controller == players::PlayerId(Entity::PLACEHOLDER)
    {
        context.controller = follow_up.player;
    }
    context.cause = follow_up.cause;
    context.with_created(follow_up.created.clone())
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use vocabulary::logic::event::Event as _;

    use super::context;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let created = vec![*p1];
        let follow_up = rules::FollowUp {
            source: *p1,
            player: p1.id,
            cause: events::Draw::ID,
            created: created.clone(),
            pair: None,
            battlefield_target: Some(*p1),
            is_agreed: true,
            replaces_controller_only_if_placeholder: false,
        };
        let event = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let built = context(&follow_up, &event, &answers);
                assert_eq!(built.source, *p1);
                assert_eq!(built.controller, p1.id);
                assert_eq!(built.cause, events::Draw::ID);
                assert_eq!(built.created, created);
                assert_eq!(built.battlefield_target, Some(*p1));
                assert!(built.agreed);
            })
            .unwrap();
    }
}
