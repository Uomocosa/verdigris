use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, MessageWriter, Query};

use crate::Did;
use crate::FACE_DOWN_CONSPIRACY;
use crate::Game;
use crate::GameEnded;
use crate::cards;
use crate::events;
use crate::rules;

const REVEAL_CAUSE: rules::EventId = rules::EventId("702.106e/reveal-conspiracy");

/// 104.1. A game ends immediately when a player wins, when the game is a draw, or when the game is
/// restarted.
///
/// # See also
///
/// 702.106e If a player leaves the game, all face-down conspiracy cards controlled by that player
/// must be revealed to all players. At the end of each game, all face-down conspiracy cards must
/// be revealed to all players.
pub fn r104_1_game_ends() -> ScheduleConfigs<ScheduleSystem> {
    (mark_the_game_ended, reveal_face_down_conspiracies).chain()
}

fn mark_the_game_ended(mut commands: Commands, game: Game) {
    if game.is_over() {
        commands.insert_resource(GameEnded);
    }
}

fn reveal_face_down_conspiracies(
    mut revealed: MessageWriter<Did<events::TurnFaceUp>>,
    mut commands: Commands,
    game: Game,
    conspiracies: Query<(bevy::prelude::Entity, &mut cards::Designations)>,
) {
    if !game.is_over() {
        return;
    }
    for (card, mut held) in conspiracies {
        if held.remove(FACE_DOWN_CONSPIRACY) {
            bevy::log::trace!(
                target: "verdigris::702.106e",
                ?card,
                "at the end of the game, a face-down conspiracy card is revealed to all players"
            );
            commands.entity(card).insert(held.clone());
            revealed.write(Did(events::TurnFaceUp {
                permanent: card,
                cause: REVEAL_CAUSE,
                counters: Vec::new(),
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::actions;
    use crate::players;
    use crate::testing::*;

    #[test]
    fn nothing_happens_after_a_player_has_won() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1, P2.life(0)]);
        game.act(p1, actions::Action::PassPriority)?;
        assert!(game.has_won(p1));
        let priority = game.priority();
        let turn = *game.turn();
        let holder: Entity = *game.priority().holder.unwrap_or(p1.id);
        game.act(holder, actions::Action::PassPriority)?;
        assert_eq!(game.priority(), priority);
        assert_eq!(*game.turn(), turn);
        Ok(())
    }

    #[test]
    fn nothing_happens_after_a_draw() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.life(0), P2.life(0)]);
        game.act(p1, actions::Action::PassPriority)?;
        assert!(game.has::<players::GameIsADraw>(p1));
        let priority = game.priority();
        let turn = *game.turn();
        let holder: Entity = *game.priority().holder.unwrap_or(p1.id);
        game.act(holder, actions::Action::PassPriority)?;
        assert_eq!(game.priority(), priority);
        assert_eq!(*game.turn(), turn);
        Ok(())
    }
}
