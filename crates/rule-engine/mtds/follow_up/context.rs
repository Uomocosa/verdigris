use crate::rules;
use magic_vocabulary::logic::event::Event;

pub fn context<'a, E: Event>(
    follow_up: &rules::FollowUp,
    event: &'a E,
    answers: &'a rules::Rules<'a, 'a>,
) -> rules::EffectContext<'a, E> {
    let mut context = rules::EffectContext::for_event(event, answers, &[], &[]);
    context.source = follow_up.source;
    context.pair = follow_up.pair;
    context.controller = follow_up.player;
    context.cause = follow_up.cause;
    context.with_created(follow_up.created.clone())
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::logic::event::Event as _;

    use super::context;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let created = vec![*p1];
        let follow_up = rules::FollowUp::new(*p1, p1.id, events::Draw::ID, created.clone())
            .with_pair(Some(magic_vocabulary::terms::LinkPair(0)));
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
                assert_eq!(built.pair, Some(magic_vocabulary::terms::LinkPair(0)));
                assert_eq!(built.battlefield_target, None);
                assert!(!built.agreed);
            })
            .unwrap();
    }
}
