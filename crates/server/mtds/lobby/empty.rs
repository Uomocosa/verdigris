use std::sync::Mutex;

use crate::{Lobby, LobbyInner};

pub fn empty() -> Lobby {
    let inner = Mutex::new(LobbyInner::default());
    Lobby(inner)
}

#[cfg(test)]
mod tests {
    use super::empty;

    #[test]
    fn test_usage() {
        let lobby = empty();
        assert_eq!(lobby.waiting_games().len(), 0);
    }
}
