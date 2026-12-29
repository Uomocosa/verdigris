use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Commands, Entity};

use crate::players;
use crate::rules;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FollowUp {
    pub source: Entity,
    pub player: players::PlayerId,
    pub cause: rules::EventId,
    pub created: Vec<Entity>,
    pub pair: Option<terms::LinkPair>,
}

impl FollowUp {
    #[must_use]
    pub const fn new(
        source: Entity,
        player: players::PlayerId,
        cause: rules::EventId,
        created: Vec<Entity>,
    ) -> Self {
        Self {
            source,
            player,
            cause,
            created,
            pair: None,
        }
    }
}

#[atomic_delegates]
impl FollowUp {
    #[must_use]
    pub const fn with_pair(self, pair: Option<terms::LinkPair>) -> Self {}

    pub fn perform(&self, effect: &logic::Effect, answers: &rules::Rules, commands: &mut Commands) {
    }

    pub fn perform_with_life_lost_by_previous_effect(
        &self,
        effect: &logic::Effect,
        answers: &rules::Rules,
        commands: &mut Commands,
        spell_or_ability: Entity,
        life_lost_by_previous_effect: u32,
    ) {
    }

    #[must_use]
    pub fn perform_counting_casts(
        &self,
        effect: &logic::Effect,
        answers: &rules::Rules,
        commands: &mut Commands,
    ) -> u32 {
    }

    #[must_use]
    pub fn perform_counting_casts_agreed(
        &self,
        effect: &logic::Effect,
        answers: &rules::Rules,
        commands: &mut Commands,
    ) -> u32 {
    }

    #[must_use]
    pub fn perform_counting_casts_with_battlefield_target(
        &self,
        effect: &logic::Effect,
        answers: &rules::Rules,
        commands: &mut Commands,
        battlefield_target: Option<Entity>,
    ) -> u32 {
    }
}

#[atomic_delegates]
impl FollowUp {
    pub(crate) fn context<'a, E: Event>(
        &self,
        event: &'a E,
        answers: &'a rules::Rules<'a, 'a>,
    ) -> rules::EffectContext<'a, E> {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::Attempt;
    use crate::events;
    use crate::testing::*;
    use crate::{effects, rules};
    use vocabulary::logic::event::Event as _;

    use super::FollowUp;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let follow_up = FollowUp::new(*p1, p1.id, events::Draw::ID, Vec::new());
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands, answers: rules::Rules| {
                let casts =
                    follow_up.perform_counting_casts(&effects::draw(1), &answers, &mut commands);
                assert_eq!(casts, 0);
                assert_eq!(follow_up.source, *p1);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut draws: bevy::prelude::MessageReader<Attempt<events::Draw>>| {
                    assert!(draws.read().any(|draw| draw.amount == 1));
                },
            )
            .unwrap();
    }
}
