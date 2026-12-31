use crate::{Command, Game, Lobby, ServerMessage};

pub fn stop_all_games(lobby: &Lobby, text: &str) {
    let mut inner = lobby.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut games: Vec<Game> = Vec::new();
    for (_, game) in inner.games.drain() {
        games.push(game);
    }
    inner.version = inner.version.saturating_add(1);
    drop(inner);
    for game in &games {
        for seat in &game.seats {
            if let Some(outbox) = &seat.outbox {
                let _sent = outbox.try_send(ServerMessage::Closed {
                    text: text.to_owned(),
                });
            }
        }
        let _sent = game.thread.send(Command::Shutdown);
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, Lobby, ServerMessage};

    use super::stop_all_games;

    #[test]
    fn test_usage() {
        let lobby = Lobby::empty();
        let (outbox, mut receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        let created =
            lobby.create_game(GameFormat::OneVsOne, None, outbox, 1, events).expect("a game");
        stop_all_games(&lobby, "The server is stopping.");
        assert_eq!(lobby.waiting_games().len(), 0);
        assert_eq!(
            receiver.try_recv(),
            Ok(ServerMessage::Closed {
                text: "The server is stopping.".to_owned()
            })
        );
        assert_eq!(created.code.len(), 4);
    }
}
