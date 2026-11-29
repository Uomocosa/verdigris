use verdigris_rule_engine::{BATTLEFIELD, GRAVEYARD, HAND, LIBRARY};

use crate::{BoardSnapshot, CardSnapshot, EngineHost, PlayerSnapshot};

pub fn snapshot(host: &mut EngineHost) -> BoardSnapshot {
    let turn = *host.game.turn();
    let priority = host.game.priority_player();
    let seats = host.players;
    let players = seats.map(|player| PlayerSnapshot {
        id: player.into(),
        life: host.game.life(player),
        hand: CardSnapshot::from_zone(&mut host.game, player, HAND),
        library: CardSnapshot::from_zone(&mut host.game, player, LIBRARY),
        graveyard: CardSnapshot::from_zone(&mut host.game, player, GRAVEYARD),
        battlefield: CardSnapshot::from_zone(&mut host.game, player, BATTLEFIELD),
    });
    BoardSnapshot {
        turn_number: turn.number,
        step: turn.step,
        active_player: *turn.active,
        priority_player: priority.map(|player| *player),
        players,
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
    }
}
