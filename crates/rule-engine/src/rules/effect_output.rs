use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Commands;

use crate::effects;
use crate::players;
use crate::rules;

pub enum EffectOutput {
    Event(rules::AnyEvent),
    CreateTokens {
        count: u32,
        definition: effects::TokenDefinition,
        owner: players::PlayerId,
    },
}

#[atomic_delegates]
impl EffectOutput {
    pub fn write(self, commands: &mut Commands, applied: &[rules::ReplacementInstance]) {}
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
                EffectOutput::Event(rules::AnyEvent::WinGame(events::WinGame { player }))
                    .write(&mut commands, &[]);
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
