use crate::events;
use bevy::prelude::{Commands, MessageReader, MessageWriter, ResMut};

use crate::Did;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::players;

/// 104.3. There are several ways to lose the game.
pub fn r104_3_lose_the_game(
    mut proceeds: MessageReader<Resolve<events::LoseGame>>,
    mut did_losses: MessageWriter<Did<events::LoseGame>>,
    mut commands: Commands,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    players: players::Players,
) {
    for happened in proceeds.read() {
        if !players.is_still_in_the_game(happened.player) {
            continue;
        }
        commands.entity(*happened.player).insert(players::Lost);
        **state_based_actions_performed = true;
        did_losses.write(Did(**happened));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Messages;

    use crate::Did;
    use crate::events;
    use crate::testing::*;

    #[test]
    fn a_player_at_zero_life_loses_the_game() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.life(0), P2]);
        game.play([p1.pass_priority()])?;
        assert!(game.has_lost(p1));
        assert!(!game.has_lost(p2));
        let lost = game
            .app
            .world()
            .resource::<Messages<Did<events::LoseGame>>>()
            .iter_current_update_messages()
            .any(|event| **event == events::LoseGame { player: p1.id });
        assert!(lost);
        Ok(())
    }
}
