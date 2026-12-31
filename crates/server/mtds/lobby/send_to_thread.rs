use crate::{Command, Lobby};

pub fn send_to_thread(lobby: &Lobby, code: &str, command: Command) -> Result<(), String> {
    let normalized = Lobby::normalized_code(code);
    let inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let game = inner
        .games
        .get(&normalized)
        .ok_or_else(|| format!("There is no game {normalized}. Check the code and try again."))?;
    let sender = game.thread.clone();
    drop(inner);
    sender
        .send(command)
        .map_err(|_| "That game is no longer available. Start a new game.".to_owned())
}

#[cfg(test)]
mod tests {
    use crate::{Command, GameFormat, Lobby};

    use super::send_to_thread;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        assert!(send_to_thread(&lobby, &created.code, Command::Shutdown).is_ok());
        assert!(send_to_thread(&lobby, "ZZZZ", Command::Shutdown).is_err());
    }
}
