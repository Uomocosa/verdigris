use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};
use verdigris_rule_engine::turns;

use crate::{BoardSnapshot, NumberedMove, OpenQuestion, PlayerView, StackItemView};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub revision: u64,
    pub turn_number: u32,
    pub step: turns::Step,
    pub active_seat: u32,
    pub priority_seat: Option<u32>,
    pub players: Vec<PlayerView>,
    pub question: Option<OpenQuestion>,
    pub winner_seat: Option<u32>,
    pub is_game_over: bool,
    pub stack: Vec<StackItemView>,
    pub moves: Vec<NumberedMove>,
}

#[atomic_delegates]
impl View {
    #[must_use]
    pub fn from_snapshot(
        board: &BoardSnapshot,
        viewer_seat: u32,
        revision: u64,
        numbered: Vec<NumberedMove>,
    ) -> Self {
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{LIGHTNING_BOLT, MOUNTAIN, MockGame, P1, P2, SWAMP};

    use crate::{ClientMessage, EngineHost, GameFormat, ServerMessage, View, WaitingGame};

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let board = host.snapshot(0);
        let view = View::from_snapshot(&board, 0, 0, Vec::new());
        assert_eq!(view.players.len(), 2);
        assert_eq!(view.players[0].hand.len(), 7);
        assert_eq!(view.turn_number, 1);
        assert_eq!(view.question, None);
        assert_eq!(view.moves.len(), 0);
    }

    #[test]
    fn both_message_directions_round_trip_through_postcard() {
        let client = ClientMessage::CreateGame {
            format: GameFormat::CommanderOneVsOne,
            deck: Some("Green-Red".to_owned()),
        };
        let bytes = postcard::to_allocvec(&client).expect("a client message serializes");
        let back: ClientMessage =
            postcard::from_bytes(&bytes).expect("a client message round-trips");
        assert_eq!(back, client);

        let mut host = EngineHost::new_two_player();
        let board = host.snapshot(0);
        let server = ServerMessage::View(Box::new(View::from_snapshot(&board, 0, 0, Vec::new())));
        let bytes = postcard::to_allocvec(&server).expect("a server message serializes");
        let back: ServerMessage =
            postcard::from_bytes(&bytes).expect("a server message round-trips");
        assert_eq!(back, server);

        let waiting = ServerMessage::WaitingGames {
            games: vec![WaitingGame {
                code: "K7QF".to_owned(),
                format: GameFormat::OneVsOne,
            }],
        };
        let bytes = postcard::to_allocvec(&waiting).expect("a waiting list serializes");
        let back: ServerMessage = postcard::from_bytes(&bytes).expect("a waiting list round-trips");
        assert_eq!(back, waiting);
    }

    #[test]
    fn the_bytes_for_the_other_seat_hide_hand_and_library_names() {
        let (game, players) = MockGame::new([
            P1.library([MOUNTAIN]).hand([LIGHTNING_BOLT]),
            P2.library([SWAMP]),
        ]);
        let mut host = EngineHost { game, players };
        let board = host.snapshot(1);
        let view = View::from_snapshot(&board, 1, 0, Vec::new());
        let bytes = postcard::to_allocvec(&view).expect("the view serializes");
        let text = String::from_utf8_lossy(&bytes);
        for hidden in ["Lightning Bolt", "Mountain", "Swamp"] {
            assert!(
                !text.contains(hidden),
                "seat 2's bytes name a hidden card ({hidden}): {text:?}"
            );
        }
        assert_eq!(
            view.players[0].hand.len(),
            1,
            "the hidden hand is still dealt"
        );
        assert_eq!(view.players[0].library.len(), 1);
        assert_eq!(view.players[1].library.len(), 1);
        assert_eq!(view.stack, Vec::new());
        assert_eq!(view.players[0].mana_pool, crate::ManaPoolView::default());
        assert!(view.players[0].exile.is_empty() && view.players[0].command_zone.is_empty());
        assert!(view.players.iter().all(|player| {
            player
                .hand
                .iter()
                .all(|card| card.attacking_seat.is_none() && card.blocking_id.is_none())
        }));
    }
}
