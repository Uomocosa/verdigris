use crate::rules;
use magic_vocabulary::logic::event::Event;

pub fn with_created<'a, E: Event>(
    context: &rules::EffectContext<'a, E>,
    created: Vec<bevy::prelude::Entity>,
) -> rules::EffectContext<'a, E> {
    rules::EffectContext {
        pair: context.pair,
        agreed: context.agreed,
        chosen_target: created.first().copied().or(context.chosen_target),
        chosen_targets: context.chosen_targets.clone(),
        created,
        source: context.source,
        controller: context.controller,
        battlefield_target: context.battlefield_target,
        players: context.players,
        event: context.event,
        hooked: context.hooked,
        answers: context.answers,
        applied: context.applied,
        cause: context.cause,
        life_lost_by_previous_effect: context.life_lost_by_previous_effect,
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

    use super::with_created;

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
                let token = Entity::from_raw_u32(1).unwrap();
                let bound = with_created(&context, vec![token]);
                assert_eq!(bound.created, vec![token]);
                assert_eq!(bound.chosen_target, Some(token));
                assert_eq!(context.chosen_target, None);
            })
            .unwrap();
    }
}
