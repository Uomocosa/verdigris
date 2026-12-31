use crate::{Command, EventSender, MagicMatch};

#[cfg(not(target_family = "wasm"))]
pub fn handle_command(
    code: &str,
    events: &EventSender,
    game: &mut Option<MagicMatch>,
    seat_count: &mut u32,
    last_moves: &mut Vec<String>,
    command: Command,
) -> bool {
    use crate::{GameEvent, GameEventKind};

    let refuse = |seat: u32, text: String| {
        let _sent = events.blocking_send(GameEvent {
            code: code.to_owned(),
            kind: GameEventKind::RefusedTo { seat, text },
        });
        true
    };
    let send_views = |match_game: &mut MagicMatch, only_seat: Option<u32>, seats: u32| {
        let mut views = Vec::new();
        match only_seat {
            Some(seat) => views.push((seat, match_game.view(seat))),
            None => {
                for seat in 0..seats {
                    views.push((seat, match_game.view(seat)));
                }
            }
        }
        let _sent = events.blocking_send(GameEvent {
            code: code.to_owned(),
            kind: GameEventKind::Views(views),
        });
    };
    match command {
        Command::Start {
            format,
            decks,
            seed,
        } => {
            *seat_count = format.players();
            match MagicMatch::new(format, &decks, seed) {
                Ok(match_game) => {
                    *game = Some(match_game);
                    if let Some(match_game) = game.as_mut() {
                        send_views(match_game, None, *seat_count);
                    }
                    true
                }
                Err(error) => {
                    let _sent = events.blocking_send(GameEvent {
                        code: code.to_owned(),
                        kind: GameEventKind::Failed {
                            text: error.to_string(),
                        },
                    });
                    false
                }
            }
        }
        Command::Take {
            seat,
            revision,
            moves,
            amounts,
        } => game.as_mut().map_or_else(
            || refuse(seat, "The game has not started yet.".to_owned()),
            |match_game| match match_game.take(seat, revision, &moves, &amounts) {
                Ok(()) => {
                    last_moves.push(format!("seat {seat}: {moves:?}"));
                    if last_moves.len() > 100 {
                        last_moves.remove(0);
                    }
                    send_views(match_game, None, *seat_count);
                    true
                }
                Err(error) => refuse(seat, error.to_string()),
            },
        ),
        Command::Refresh { seat } => {
            if let Some(match_game) = game.as_mut() {
                send_views(match_game, Some(seat), *seat_count);
            }
            true
        }
        Command::SetAutoPass {
            seat,
            is_auto_pass_enabled,
        } => {
            if let Some(match_game) = game.as_mut() {
                match_game.set_auto_pass(seat, is_auto_pass_enabled);
                send_views(match_game, None, *seat_count);
            }
            true
        }
        Command::Restart { seed } => {
            if let Some(match_game) = game.as_mut() {
                match_game.restart(seed);
                send_views(match_game, None, *seat_count);
            }
            true
        }
        Command::Shutdown => false,
    }
}

#[cfg(target_family = "wasm")]
pub fn handle_command(
    _code: &str,
    _events: &EventSender,
    _game: &mut Option<MagicMatch>,
    _seat_count: &mut u32,
    _last_moves: &mut Vec<String>,
    _command: Command,
) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use crate::{Command, GameFormat, MagicMatch};

    use super::handle_command;

    #[test]
    fn test_usage() {
        #[cfg(not(target_family = "wasm"))]
        let (events, mut inbox) = tokio::sync::mpsc::channel(8);
        #[cfg(target_family = "wasm")]
        let (events, mut inbox) = std::sync::mpsc::channel();
        let mut game: Option<MagicMatch> = None;
        let mut seat_count: u32 = 0;
        let mut last_moves: Vec<String> = Vec::new();
        let started = handle_command(
            "TEST",
            &events,
            &mut game,
            &mut seat_count,
            &mut last_moves,
            Command::Start {
                format: GameFormat::OneVsOne,
                decks: vec!["Green-Red".to_owned(), "Blue-Black".to_owned()],
                seed: 7,
            },
        );
        assert!(started);
        assert!(game.is_some());
        let _ = inbox.try_recv();
    }
}
