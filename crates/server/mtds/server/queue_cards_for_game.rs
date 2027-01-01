use crate::magic_match;
use crate::{GameFormat, Lobby, MagicMatch, Server};

pub fn queue_cards_for_game(server: &Server, code: &str) {
    let normalized = Lobby::normalized_code(code);
    let snapshot = server
        .lobby
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .games
        .get(&normalized)
        .map(|game| {
            let decks: Vec<Option<String>> =
                game.seats.iter().map(|seat| seat.deck.clone()).collect();
            (game.format, decks)
        });
    let Some((format, decks)) = snapshot else {
        return;
    };
    let defaults = MagicMatch::ready_deck_names(format);
    let mut used: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for (seat_index, deck) in decks.iter().enumerate() {
        let deck_name = deck.as_ref().map_or_else(
            || {
                defaults
                    .iter()
                    .find(|candidate| !used.contains(candidate))
                    .cloned()
                    .unwrap_or_default()
            },
            String::clone,
        );
        used.push(deck_name.clone());
        let deck_cards: Vec<String> = match format {
            GameFormat::OneVsOne => match deck_name.as_str() {
                "Green-Red" => magic_match::constants::GREEN_RED_DECK
                    .iter()
                    .map(|name| (*name).to_owned())
                    .collect(),
                "Blue-Black" => magic_match::constants::BLUE_BLACK_DECK
                    .iter()
                    .map(|name| (*name).to_owned())
                    .collect(),
                _ => Vec::new(),
            },
            GameFormat::CommanderOneVsOne => {
                match MagicMatch::commander_deck(&deck_name, 0, seat_index) {
                    Ok((commander, library)) => std::iter::once(commander.name.as_str().to_owned())
                        .chain(library.iter().map(|definition| definition.name.as_str().to_owned()))
                        .collect(),
                    Err(_) => Vec::new(),
                }
            }
        };
        names.extend(deck_cards);
    }
    server.queue_card_images(&names);
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex, mpsc};

    use crate::card_images;
    use crate::{CardImageDownloader, ClientMessage, ConnState, GameFormat, Server, ServerMessage};

    use super::queue_cards_for_game;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let (checked, wait_for_check) = mpsc::channel::<()>();
        let wait_for_check = Mutex::new(wait_for_check);
        let source: Arc<dyn card_images::traits::image_source::ImageSource> =
            Arc::new(move |_name: &str| {
                let _ = wait_for_check.lock().unwrap().recv();
                Err(card_images::ImageFetchError::Unavailable)
            });
        let downloader = Arc::new(CardImageDownloader::new(
            dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        ));
        let server = Server::from_parts_with_card_images(
            "s".to_owned(),
            PathBuf::from("page"),
            dir.path().to_path_buf(),
            Arc::clone(&downloader),
        );
        let mut conn = ConnState {
            code: None,
            seat: 0,
            connection_id: 1,
        };
        let (outbox, _receiver) = tokio::sync::mpsc::channel(4);
        let (events, _event_receiver) = tokio::sync::mpsc::channel(4);
        server.set_events_sender(Some(events));
        let replies = server.on_client_message(
            &mut conn,
            ClientMessage::CreateGame {
                format: GameFormat::OneVsOne,
                deck: None,
            },
            &outbox,
        );
        let code = match replies.first() {
            Some(ServerMessage::Joined { code, .. }) => code.clone(),
            other => panic!("expected Joined, got {other:?}"),
        };
        queue_cards_for_game(&server, &code);
        assert!(server.card_images.is_queued("Grizzly Bears"));
        assert!(server.card_images.is_queued("Forest"));
        assert!(server.card_images.is_queued("Murder"));
        drop(checked);
    }
}
