use std::sync::mpsc::Receiver;

use crate::{Command, EventSender};
#[cfg(not(target_family = "wasm"))]
use crate::{GameEvent, GameEventKind};

#[cfg(not(target_family = "wasm"))]
pub fn run_loop(code: &str, receiver: &Receiver<Command>, events: &EventSender) {
    use crate::{GameThread, MagicMatch};

    let mut game: Option<MagicMatch> = None;
    let mut seat_count: u32 = 0;
    let mut last_moves: Vec<String> = Vec::new();
    while let Ok(command) = receiver.recv() {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            GameThread::handle_command(
                code,
                events,
                &mut game,
                &mut seat_count,
                &mut last_moves,
                command,
            )
        }));
        match outcome {
            Ok(true) => {}
            Ok(false) => return,
            Err(payload) => {
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|text| (*text).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "unknown panic".to_owned());
                eprintln!(
                    "verdigris-server: game {code} crashed: {message}; last moves: {}",
                    last_moves.join(" | ")
                );
                let _sent = events.blocking_send(GameEvent {
                    code: code.to_owned(),
                    kind: GameEventKind::Crashed {
                        text: "The game crashed. Start a new game from the home page.".to_owned(),
                    },
                });
                return;
            }
        }
    }
}

#[cfg(target_family = "wasm")]
pub fn run_loop(_code: &str, _receiver: &Receiver<Command>, _events: &EventSender) {}

#[cfg(test)]
mod tests {
    use crate::Command;

    use super::run_loop;

    #[test]
    fn test_usage() {
        #[cfg(not(target_family = "wasm"))]
        let (events, mut inbox) = tokio::sync::mpsc::channel(1);
        #[cfg(target_family = "wasm")]
        let (events, mut inbox) = std::sync::mpsc::channel();
        let (command_sender, receiver) = std::sync::mpsc::channel::<Command>();
        let code = "TEST".to_owned();
        let send_result = command_sender.send(Command::Shutdown);
        assert!(send_result.is_ok());
        run_loop(&code, &receiver, &events);
        assert_eq!(code, "TEST");
        #[cfg(not(target_family = "wasm"))]
        assert!(!events.is_closed());
        #[cfg(not(target_family = "wasm"))]
        let no_event_is_empty = matches!(
            inbox.try_recv(),
            Err(tokio::sync::mpsc::error::TryRecvError::Empty)
        );
        #[cfg(target_family = "wasm")]
        let no_event_is_empty =
            matches!(inbox.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty));
        assert!(no_event_is_empty);
        assert!(send_result.is_ok());
    }
}
