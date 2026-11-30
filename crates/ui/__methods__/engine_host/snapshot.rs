use bevy::prelude::Entity;
use verdigris_rule_engine::{BATTLEFIELD, GRAVEYARD, HAND, LIBRARY};

use crate::{BoardSnapshot, CardSnapshot, EngineHost, PlayerSnapshot};

pub fn snapshot(host: &mut EngineHost) -> BoardSnapshot {
    let turn = *host.game.turn();
    let priority = host.game.priority_player();
    let seats = host.players;
    let viewer = seats[0];
    let players = seats.map(|player| PlayerSnapshot {
        id: player.into(),
        life: host.game.life(player),
        hand: CardSnapshot::from_zone(&mut host.game, player, HAND, viewer),
        library: CardSnapshot::from_zone(&mut host.game, player, LIBRARY, viewer),
        graveyard: CardSnapshot::from_zone(&mut host.game, player, GRAVEYARD, viewer),
        battlefield: CardSnapshot::from_zone(&mut host.game, player, BATTLEFIELD, viewer),
    });
    let winner = seats.iter().copied().find(|player| host.game.has_won(*player)).or_else(|| {
        let mut losers = seats.iter().copied().filter(|player| host.game.has_lost(*player));
        let first = losers.next()?;
        losers.next().is_none().then(|| seats.iter().copied().find(|player| *player != first))?
    });
    BoardSnapshot {
        turn_number: turn.number,
        step: turn.step,
        active_player: *turn.active,
        priority_player: priority.map(|player| *player),
        players,
        pending_choice: host.game.pending_choice(),
        winner: winner.map(Entity::from),
        is_game_over: winner.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::snapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let board = snapshot(&mut host);
        assert_eq!(board.turn_number, 1);
        assert_eq!(
            board.players.first().map_or(0, |player| player.library.len()),
            20
        );
        assert_eq!(board.pending_choice, None);
        assert_eq!(board.winner, None);
        assert!(!board.is_game_over);
    }
}
