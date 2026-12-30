use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Commands, Entity};

use crate::abilities;
use crate::effects;
use crate::players;
use crate::rules;
use magic_vocabulary::logic;

pub enum EffectOutput {
    Event(rules::AnyEvent),
    CreateTokens {
        count: u32,
        definition: effects::TokenDefinition,
        owner: players::PlayerId,
        enters_tapped: bool,
        attacking: Option<players::PlayerId>,
        then: Option<Box<logic::Effect>>,
    },
    CreateCopyTokens {
        count: u32,
        definition: logic::CardDefinition,
        owner: players::PlayerId,
        enters_tapped: bool,
        attacking: Option<players::PlayerId>,
        then: Option<Box<logic::Effect>>,
    },
    CreateCardCopy {
        definition: logic::CardDefinition,
        owner: players::PlayerId,
        zone: Entity,
        then: Option<Box<logic::Effect>>,
    },
    CreateDelayedTrigger {
        source: Entity,
        controller: players::PlayerId,
        ability: Box<abilities::TriggeredAbility>,
        created: Vec<Entity>,
    },
    BecomeAttacking {
        tokens: Vec<Entity>,
        player: players::PlayerId,
    },
}

impl EffectOutput {
    #[must_use]
    pub const fn carries_then(&self) -> bool {
        match self {
            Self::Event(rules::AnyEvent::MoveToZone(event)) => event.then.is_some(),
            Self::Event(rules::AnyEvent::LoseLife(event)) => event.then.is_some(),
            Self::Event(rules::AnyEvent::Search(event)) => event.then.is_some(),
            Self::Event(rules::AnyEvent::LookAtTop(event)) => event.then.is_some(),
            Self::Event(rules::AnyEvent::ExileFromTop(event)) => event.then.is_some(),
            Self::Event(rules::AnyEvent::RevealTop(event)) => event.then.is_some(),
            Self::Event(rules::AnyEvent::RequestChoose(event)) => event.then.is_some(),
            _ => false,
        }
    }
}

#[atomic_delegates]
impl EffectOutput {
    pub fn write(
        self,
        commands: &mut Commands,
        applied: &[rules::ReplacementInstance],
    ) -> (Vec<bevy::prelude::Entity>, Option<logic::Effect>) {
    }
}

#[atomic_delegates]
impl EffectOutput {
    pub(crate) fn mark_attacking(
        commands: &mut Commands,
        created: &[Entity],
        attacking: Option<players::PlayerId>,
    ) {
    }

    pub(crate) fn spawn_token(
        commands: &mut Commands,
        token_definition: logic::CardDefinition,
        owner: players::PlayerId,
        applied: &[rules::ReplacementInstance],
        is_copy: bool,
        enters_tapped: bool,
    ) -> Entity {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, MessageReader};

    use crate::Attempt;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::EffectOutput;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                let (created, then) =
                    EffectOutput::Event(rules::AnyEvent::WinGame(events::WinGame { player }))
                        .write(&mut commands, &[]);
                assert_eq!(created, Vec::<bevy::prelude::Entity>::new());
                assert!(then.is_none());
                assert!(
                    !EffectOutput::Event(rules::AnyEvent::WinGame(events::WinGame { player }))
                        .carries_then()
                );
                assert!(
                    EffectOutput::Event(rules::AnyEvent::Search(events::Search {
                        player,
                        cause: rules::EventId("608.2/resolve"),
                        source: bevy::prelude::Entity::PLACEHOLDER,
                        spell: bevy::prelude::Entity::PLACEHOLDER,
                        count: 1,
                        filter: magic_vocabulary::card_text::card(),
                        zone: crate::LIBRARY.of(magic_vocabulary::YOU).into(),
                        then: Some(Box::new(crate::effects::draw(1))),
                        found: Vec::new(),
                    }))
                    .carries_then()
                );
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut attempts: MessageReader<Attempt<events::WinGame>>| {
                    assert!(attempts.read().any(|attempt| **attempt == events::WinGame { player }));
                },
            )
            .unwrap();
    }
}
