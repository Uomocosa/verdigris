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
        events: EventSender,
    ) -> Result<CreatedGame, String> {
    }

    pub fn join_game(
        &self,
        code: &str,
        deck: Option<String>,
        outbox: Outbox,
    ) -> Result<CreatedGame, String> {
    }

    pub fn rejoin_game(
        &self,
        code: &str,
        seat: u32,
        token: &str,
        outbox: Outbox,
    ) -> Result<CreatedGame, String> {
    }

    pub fn waiting_games(&self) -> Vec<WaitingGame> {}

    pub fn waiting_version(&self) -> u64 {}

    pub fn all_seat_outboxes(&self, code: &str) -> Vec<Option<Outbox>> {}

    pub fn send_to_thread(&self, code: &str, command: Command) -> Result<(), String> {}

    pub fn note_game_over(&self, code: &str, is_game_over: bool) {}

    pub fn mark_new_game_request(&self, code: &str, seat: u32) -> Result<bool, String> {}

    pub fn disconnect_seat(&self, code: &str, seat: u32) {}

    pub fn remove_game(&self, code: &str) {}

    pub fn remove_idle_games(&self, now_millis: u64) {}

    pub fn stop_all_games(&self, text: &str) {}

    pub fn new_secret() -> String {}

    pub fn new_code() -> String {}

    pub fn new_token() -> String {}

    pub fn new_seed() -> u64 {}

    pub fn now_millis() -> u64 {}
}

#[atomic_delegates]
impl Lobby {
    pub(crate) fn random_bytes(count: usize) -> Vec<u8> {}

    pub(crate) fn random_text(length: usize, alphabet: &'static [u8]) -> String {}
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
        assert_eq!(Lobby::new_code().len(), 4);
        assert_eq!(Lobby::normalized_code(" k7-qf "), "K7QF");
    }
}
