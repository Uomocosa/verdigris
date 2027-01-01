use std::sync::Mutex;

use derive_more::Deref;

use atomic_delegate_macros::atomic_delegates;

use crate::{Command, CreatedGame, EventSender, GameFormat, LobbyInner, Outbox, WaitingGame};

#[derive(Deref)]
pub struct Lobby(pub Mutex<LobbyInner>);

#[atomic_delegates]
impl Lobby {
    pub fn empty() -> Self {}
}

#[atomic_delegates]
impl Lobby {
    pub fn create_game(
        &self,
        format: GameFormat,
        deck: Option<String>,
        outbox: Outbox,
        connection_id: u64,
        events: EventSender,
    ) -> Result<CreatedGame, String> {
    }

    pub fn join_game(
        &self,
        code: &str,
        deck: Option<String>,
        outbox: Outbox,
        connection_id: u64,
    ) -> Result<CreatedGame, String> {
    }

    pub fn rejoin_game(
        &self,
        code: &str,
        seat: u32,
        token: &str,
        outbox: Outbox,
        connection_id: u64,
    ) -> Result<CreatedGame, String> {
    }

    pub fn create_prepared_game(
        &self,
        turn_number: u32,
        step: verdigris_rule_engine::turns::Step,
        setups: [verdigris_rule_engine::testing::PlayerSetup; 2],
        events: EventSender,
    ) -> Result<CreatedGame, String> {
    }

    pub fn waiting_games(&self) -> Vec<WaitingGame> {}

    pub fn waiting_version(&self) -> u64 {}

    pub fn all_seat_outboxes(&self, code: &str) -> Vec<Option<Outbox>> {}

    pub fn all_seat_connection_ids(&self, code: &str) -> Vec<u64> {}

    pub fn send_to_thread(&self, code: &str, command: Command) -> Result<(), String> {}

    pub fn note_game_over(&self, code: &str, is_game_over: bool) {}

    pub fn mark_new_game_request(&self, code: &str, seat: u32) -> Result<bool, String> {}

    pub fn disconnect_seat(&self, code: &str, seat: u32, connection_id: u64) {}

    pub fn is_current_connection(&self, code: &str, seat: u32, connection_id: u64) -> bool {}

    pub fn remove_game(&self, code: &str) {}

    pub fn leave_waiting_game(&self, code: &str, seat: u32, connection_id: u64) -> bool {}

    pub fn remove_idle_games(&self, now_millis: u64) {}

    pub fn stop_all_games(&self, text: &str) {}

    pub fn new_secret() -> Result<String, String> {}

    pub fn new_code() -> Result<String, String> {}

    pub fn new_token() -> Result<String, String> {}

    pub fn new_seed() -> Result<u64, String> {}

    pub fn now_millis() -> u64 {}
}

#[atomic_delegates]
impl Lobby {
    pub(crate) fn random_bytes_from_path(path: &str, count: usize) -> Result<Vec<u8>, String> {}

    pub(crate) fn random_text(length: usize, alphabet: &'static [u8]) -> Result<String, String> {}
}

#[rustfmt::skip]
impl Lobby {
    pub(crate) fn random_bytes(count: usize) -> Result<Vec<u8>, String> { Self::random_bytes_from_path("/dev/urandom", count) }
}

#[rustfmt::skip]
impl Lobby {
    pub(crate) fn normalized_code(code: &str) -> String { code.chars().filter(char::is_ascii_alphanumeric).flat_map(char::to_uppercase).collect() }
}

#[cfg(test)]
mod tests {
    use super::Lobby;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        assert_eq!(lobby.waiting_games().len(), 0);
        assert_eq!(Lobby::new_code().expect("a code").len(), 4);
        assert_eq!(Lobby::normalized_code(" k7-qf "), "K7QF");
        assert_eq!(Lobby::random_bytes(16).expect("random bytes").len(), 16);
    }
}
