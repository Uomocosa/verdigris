use bevy::prelude::Entity;
use verdigris_rule_engine::actions;

use crate::{BoardSnapshot, NumberedMove, OpenQuestion, PlayerView, StackItemView, View};

pub fn from_snapshot(
    board: &BoardSnapshot,
    viewer_seat: u32,
    revision: u64,
    numbered: Vec<NumberedMove>,
) -> View {
    let seat_of = |player: Entity| {
        board
            .players
            .iter()
            .position(|seat| seat.id == player)
            .map(|seat| u32::try_from(seat).unwrap_or(u32::MAX))
    };
    let viewer =
        board.players.get(usize::try_from(viewer_seat).unwrap_or(usize::MAX)).map(|seat| seat.id);
    let question = board.pending_choice.as_ref().and_then(|choice| {
        if Some(*choice.player()) != viewer {
            return None;
        }
        let source = match choice {
            actions::Choice::Pick(pick) => pick.source,
            actions::Choice::CombatDamage(damage) => {
                damage.needed.first().map(|assignment| assignment.source)
            }
            actions::Choice::Replacement(_) => None,
            actions::Choice::Modes(modes) => Some(modes.source),
            actions::Choice::Number(number) => Some(number.source),
        };
        let card = source.and_then(|entity| {
            board
                .players
                .iter()
                .flat_map(|seat| {
                    seat.hand
                        .iter()
                        .chain(seat.library.iter())
                        .chain(seat.graveyard.iter())
                        .chain(seat.battlefield.iter())
                })
                .find(|card| card.entity == entity)
                .map(|card| card.entity.to_bits())
        });
        Some(OpenQuestion::from_choice(choice, card))
    });
    View {
        revision,
        turn_number: board.turn_number,
        step: board.step,
        active_seat: seat_of(board.active_player).unwrap_or(0),
        priority_seat: board.priority_player.and_then(seat_of),
        players: board
            .players
            .iter()
            .enumerate()
            .map(|(seat, player)| {
                PlayerView::from_snapshot(u32::try_from(seat).unwrap_or(u32::MAX), player)
            })
            .collect(),
        question,
        winner_seat: board.winner.and_then(seat_of),
        is_game_over: board.is_game_over,
        stack: board.stack.iter().map(StackItemView::from).collect(),
        moves: numbered,
    }
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::from_snapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let board = host.snapshot(1);
        let view = from_snapshot(&board, 1, 0, Vec::new());
        assert_eq!(view.players.len(), 2);
        assert!(view.players[1].hand.iter().all(|card| card.name.is_some()));
        assert!(view.players[0].hand.iter().all(|card| card.name.is_none()));
    }
}
