use std::collections::VecDeque;

use atomic_delegate_macros::atomic_delegates;
use verdigris_server::{ClientMessage, GameFormat, ServerMessage, View, WaitingGame};

use crate::BoardView;
use crate::StoredSeat;
use crate::online::{
    Connect, JoinState, PageElement, RETRY_FIRST_MS, RETRY_LATER_MS, RETRY_SECOND_MS,
    RETRY_THIRD_MS, Screen, StoredSeatAction,
};
use crate::views;

pub struct Session {
    pub screen: Screen,
    pub base: String,
    pub link_code: Option<String>,
    pub code: Option<String>,
    pub seat: Option<u32>,
    pub token: Option<String>,
    pub format: GameFormat,
    pub deck: Option<String>,
    pub decks: Vec<String>,
    pub waiting_games: Vec<WaitingGame>,
    pub view: Option<View>,
    pub toast: Option<String>,
    pub toast_serial: u64,
    pub closed_text: Option<String>,
    pub is_connected: bool,
    pub connect: Connect,
    pub retry_at_ms: Option<u64>,
    pub retry_step: usize,
    pub now_ms: u64,
    pub outgoing: VecDeque<ClientMessage>,
    pub stored_action: StoredSeatAction,
    pub pending_address: Option<String>,
    pub pending_copy: Option<String>,
    pub copy_until_ms: Option<u64>,
    pub copy_failed: bool,
    pub join_state: JoinState,
    pub board_elements: Vec<PageElement>,
    pub last_poll: String,
    pub change_serial: u64,
    pub notified_serial: u64,
    pub board_app: Option<gpui::AsyncApp>,
    pub board_entity: Option<gpui::WeakEntity<BoardView>>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            screen: Screen::Start,
            base: String::new(),
            link_code: None,
            code: None,
            seat: None,
            token: None,
            format: GameFormat::OneVsOne,
            deck: None,
            decks: Vec::new(),
            waiting_games: Vec::new(),
            view: None,
            toast: None,
            toast_serial: 0,
            closed_text: None,
            is_connected: false,
            connect: Connect::Yes,
            retry_at_ms: None,
            retry_step: 0,
            now_ms: 0,
            outgoing: VecDeque::new(),
            stored_action: StoredSeatAction::None,
            pending_address: None,
            pending_copy: None,
            copy_until_ms: None,
            copy_failed: false,
            join_state: JoinState::None,
            board_elements: Vec::new(),
            last_poll: String::new(),
            change_serial: 0,
            notified_serial: 0,
            board_app: None,
            board_entity: None,
        }
    }
}

#[atomic_delegates]
impl Session {
    pub fn start(
        &mut self,
        base: String,
        link_code: Option<String>,
        stored: Option<&StoredSeat>,
        now_ms: u64,
    ) {
    }

    pub fn socket_opened(&mut self, now_ms: u64) {}

    pub fn socket_closed(&mut self, now_ms: u64) {}

    pub fn tick(&mut self, now_ms: u64) {}

    pub fn handle_server(&mut self, message: ServerMessage, now_ms: u64) {}

    pub fn choose_format(&mut self, format: GameFormat) {}

    pub fn create_game(&mut self) {}

    pub fn join_game(&mut self, code: String) {}

    pub fn back(&mut self) {}

    pub fn copy_link(&mut self, now_ms: u64) {}

    pub fn copy_failed(&mut self) {}

    #[must_use]
    pub fn board_view(&self) -> Option<View> {}

    #[must_use]
    pub fn rotated_view(view: &View, seat: u32) -> View {}

    #[must_use]
    pub fn deck_symbols(name: &str) -> Vec<String> {}

    pub fn publish_clickables(&mut self, clickables: &[views::Clickable], view: &View) {}

    pub fn ui_json(&mut self) -> String {}

    #[must_use]
    pub fn state_json(&self) -> serde_json::Value {}

    #[must_use]
    pub fn zones_json(&self) -> Vec<serde_json::Value> {}

    #[must_use]
    pub fn formats_json(&self) -> Vec<serde_json::Value> {}

    pub fn with_global<T>(work: impl FnOnce(&mut Session) -> T) -> T {}

    pub fn register_board(&mut self, app: gpui::AsyncApp, entity: gpui::WeakEntity<BoardView>) {}

    pub fn notify_board(&mut self) -> bool {}
}

impl Session {
    pub fn publish_screen_elements(&mut self, elements: Vec<PageElement>) {
        if self.board_elements != elements {
            self.board_elements = elements;
        }
    }

    pub fn handle_bytes(&mut self, bytes: &[u8], now_ms: u64) {
        if let Some(message) = ServerMessage::from_bytes(bytes) {
            self.handle_server(message, now_ms);
        }
    }

    pub fn choose_deck(&mut self, name: String) {
        self.change_serial = self.change_serial.saturating_add(1);
        if self.decks.contains(&name) {
            self.deck = Some(name);
        }
    }

    pub fn queue_take(&mut self, revision: u64, moves: &[u32], amounts: &[u32]) {
        if self.is_connected && self.screen == Screen::Board {
            self.outgoing.push_back(ClientMessage::TakeMoves {
                revision,
                moves: moves.to_vec(),
                amounts: amounts.to_vec(),
            });
        }
    }

    pub fn queue_new_game(&mut self) {
        if self.is_connected {
            self.outgoing.push_back(ClientMessage::NewGame);
        }
    }

    pub fn queue_set_auto_pass(&mut self, is_enabled: bool) {
        if self.is_connected {
            self.outgoing.push_back(ClientMessage::SetAutoPass {
                enabled: is_enabled,
            });
        }
    }

    #[must_use]
    pub const fn retry_delay_ms(step: usize) -> u64 {
        match step {
            0 => RETRY_FIRST_MS,
            1 => RETRY_SECOND_MS,
            2 => RETRY_THIRD_MS,
            _ => RETRY_LATER_MS,
        }
    }
}

#[rustfmt::skip]
impl Session {
    pub fn reset_global() { Self::with_global(|session| *session = Self::new()); }
    pub fn take_outgoing(&mut self) -> Option<ClientMessage> { self.outgoing.pop_front() }
}

#[cfg(test)]
mod tests {
    use verdigris_server::{ClientMessage, GameFormat, MagicMatch, ServerMessage, WaitingGame};

    use super::Session;
    use crate::online;

    #[test]
    fn test_usage() {
        let mut session = Session::new();
        session.start("http://x.test/SECRET".to_owned(), None, None, 0);
        session.create_game();
        session.socket_closed(0);
        assert_eq!(session.take_outgoing(), None);
        session.create_game();
        session.create_game();
        assert_eq!(session.connect, online::Connect::Yes);
        session.socket_opened(0);
        assert!(matches!(
            session.take_outgoing(),
            Some(ClientMessage::CreateGame { .. })
        ));
        assert_eq!(session.take_outgoing(), None);

        session.start("http://x.test/SECRET".to_owned(), None, None, 0);
        session.socket_opened(0);
        assert_eq!(session.take_outgoing(), None);
        session.handle_server(
            ServerMessage::WaitingGames {
                games: vec![WaitingGame {
                    code: "K7QF".to_owned(),
                    format: GameFormat::OneVsOne,
                }],
            },
            0,
        );
        session.create_game();
        assert!(matches!(
            session.take_outgoing(),
            Some(ClientMessage::CreateGame { .. })
        ));
        session.handle_server(
            ServerMessage::Joined {
                code: "K7QF".to_owned(),
                seat: 0,
                token: "token-0".to_owned(),
            },
            10,
        );
        assert_eq!(session.screen, online::Screen::Waiting);
        let poll = session.ui_json();
        assert!(poll.contains("http://x.test/SECRET/game/K7QF"), "{poll}");
        assert!(poll.contains("\"store_seat\""), "{poll}");
        session.handle_server(ServerMessage::WaitingForOtherPlayer, 20);
        let mut game = MagicMatch::new(
            GameFormat::OneVsOne,
            &["Green-Red".to_owned(), "Blue-Black".to_owned()],
            7,
        )
        .expect("a ready game");
        let view = game.view(0);
        let revision = view.revision;
        session.handle_server(ServerMessage::View(Box::new(view)), 30);
        assert_eq!(session.screen, online::Screen::Board);
        assert_eq!(
            session.board_view().expect("a board view").revision,
            revision
        );
        session.queue_take(revision, &[1], &[]);
        assert!(matches!(
            session.take_outgoing(),
            Some(ClientMessage::TakeMoves { revision: queued, .. }) if queued == revision
        ));
    }

    #[test]
    fn reconnects_with_the_stored_seat_and_forgets_a_refused_one() {
        let mut session = Session::new();
        session.start("http://x.test/SECRET".to_owned(), None, None, 0);
        session.socket_opened(0);
        session.handle_server(
            ServerMessage::Joined {
                code: "K7QF".to_owned(),
                seat: 1,
                token: "token-1".to_owned(),
            },
            0,
        );
        session.socket_closed(100);
        session.tick(100 + Session::retry_delay_ms(0) - 1);
        assert!(!session.ui_json().contains("\"connect\":true"));
        session.tick(100 + Session::retry_delay_ms(0));
        assert!(session.ui_json().contains("\"connect\":true"));
        session.socket_opened(2_000);
        assert!(matches!(
            session.take_outgoing(),
            Some(ClientMessage::Rejoin { code, seat: 1, token }) if code == "K7QF" && token == "token-1"
        ));
        session.socket_closed(3_000);
        session.tick(3_000 + Session::retry_delay_ms(0));
        session.socket_opened(5_000);
        let _ = session.take_outgoing();
        session.handle_server(
            ServerMessage::Refused {
                text: "There is no game K7QF.".to_owned(),
            },
            5_100,
        );
        assert_eq!(session.screen, online::Screen::Start);
        assert_eq!(session.code, None);
        assert!(session.ui_json().contains("\"forget_seat\":true"));
    }

    #[test]
    fn a_refused_join_code_and_a_closed_game_land_on_their_screens() {
        let mut session = Session::new();
        session.start("http://x.test/SECRET".to_owned(), None, None, 0);
        session.socket_opened(0);
        session.join_game("ZZZZ".to_owned());
        assert!(matches!(
            session.take_outgoing(),
            Some(ClientMessage::JoinGame { .. })
        ));
        session.handle_server(
            ServerMessage::Refused {
                text: "That game is already full.".to_owned(),
            },
            10,
        );
        assert_eq!(session.screen, online::Screen::Start);
        assert_eq!(session.toast.as_deref(), Some("That game is already full."));
        session.handle_server(
            ServerMessage::Closed {
                text: "The game crashed.".to_owned(),
            },
            20,
        );
        assert_eq!(session.screen, online::Screen::Closed);
        assert_eq!(session.closed_text.as_deref(), Some("The game crashed."));
        session.back();
        assert_eq!(session.screen, online::Screen::Start);
        assert!(session.ui_json().contains("\"reconnect\":true"));
    }

    #[test]
    fn the_exported_list_hides_the_opponents_hand_cards() {
        use crate::{BoardLayout, BoardView};

        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 11).expect("a ready game");
        let seat_zero_view = game.view(0);
        let seat_one_view = game.view(1);
        let own_names: Vec<String> =
            seat_one_view.players[1].hand.iter().filter_map(|card| card.name.clone()).collect();
        let hidden_names: Vec<String> = seat_zero_view.players[0]
            .hand
            .iter()
            .filter_map(|card| card.name.clone())
            .filter(|name| !own_names.contains(name))
            .collect();
        let mut session = Session::new();
        session.start("http://x.test/SECRET".to_owned(), None, None, 0);
        session.socket_opened(0);
        session.handle_server(
            ServerMessage::Joined {
                code: "K7QF".to_owned(),
                seat: 1,
                token: "token-1".to_owned(),
            },
            0,
        );
        session.handle_server(ServerMessage::View(Box::new(seat_one_view)), 10);
        let rotated = session.board_view().expect("the rotated view");
        assert_eq!(rotated.players[0].seat, 0, "the viewer is the local player");
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let clickables = BoardView::clickables(&rotated, &layout, None, &[], false, &[]);
        session.publish_clickables(&clickables, &rotated);
        let poll = session.ui_json();
        for hidden in &hidden_names {
            assert!(
                !poll.contains(hidden),
                "the list names a hidden card {hidden}"
            );
        }
    }
}
