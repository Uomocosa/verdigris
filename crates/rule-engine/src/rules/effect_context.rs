use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::players;
use crate::rules;
use magic_vocabulary::logic::event::Event;

#[derive(Clone)]
pub struct EffectContext<'a, E: Event> {
    pub source: Entity,
    pub controller: players::PlayerId,
    pub chosen_target: Option<Entity>,
    pub chosen_targets: Vec<Entity>,
    pub battlefield_target: Option<Entity>,
    pub created: Vec<Entity>,
    pub players: &'a [players::PlayerId],
    pub event: &'a E,
    pub hooked: Option<&'a E>,
    pub answers: &'a rules::Rules<'a, 'a>,
    pub applied: &'a [rules::ReplacementInstance],
    pub cause: rules::EventId,
    pub life_lost_by_previous_effect: u32,
    pub pair: Option<magic_vocabulary::terms::LinkPair>,
    pub agreed: bool,
}

#[atomic_delegates]
impl<'a, E: Event> EffectContext<'a, E> {
    #[must_use]
    pub fn for_event(
        event: &'a E,
        answers: &'a rules::Rules<'a, 'a>,
        applied: &'a [rules::ReplacementInstance],
        players: &'a [players::PlayerId],
    ) -> EffectContext<'a, E> {
    }

    #[must_use]
    pub fn with_created(&self, created: Vec<Entity>) -> Self {}

    #[must_use]
    pub fn delayed_trigger_source(&self) -> Entity {}
}

#[atomic_delegates]
impl<E: Event> EffectContext<'_, E> {
    #[must_use]
    pub(crate) fn resolve_subject(
        &self,
        subject: &magic_vocabulary::terms::Subject,
    ) -> Vec<players::PlayerId> {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::logic::event::Event;

    use super::EffectContext;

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
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                assert_eq!(context.controller, player);
                assert_eq!(context.cause, events::Draw::ID);
                let token = bevy::prelude::Entity::from_raw_u32(1).unwrap();
                let bound = context.with_created(vec![token]);
                assert_eq!(bound.created, vec![token]);
                assert_eq!(bound.chosen_target, Some(token));
            })
            .unwrap();
    }
}
