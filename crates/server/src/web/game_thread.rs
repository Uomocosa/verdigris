use std::sync::mpsc::{Receiver, Sender};

use derive_more::Deref;

use atomic_delegate_macros::atomic_delegates;

use crate::{Command, EventSender, MagicMatch};

#[derive(Deref)]
pub struct GameThread(pub Sender<Command>);

#[atomic_delegates]
impl GameThread {
    pub fn from_spawn(code: String, events: EventSender) -> Self {}
}

#[atomic_delegates]
impl GameThread {
    pub(crate) fn run_loop(code: &str, receiver: &Receiver<Command>, events: &EventSender) {}

    pub(crate) fn handle_command(
        code: &str,
        events: &EventSender,
        game: &mut Option<MagicMatch>,
        seat_count: &mut u32,
        last_moves: &mut Vec<String>,
        command: Command,
    ) -> bool {
    }
}

#[cfg(test)]
mod tests {
    use super::GameThread;

    #[test]
    fn test_usage() {
        #[cfg(not(target_family = "wasm"))]
        let (events, mut received) = tokio::sync::mpsc::channel(1);
        #[cfg(target_family = "wasm")]
        let (events, mut received) = std::sync::mpsc::channel();
        let thread = GameThread::from_spawn("TEST".to_owned(), events);
        assert!(thread.send(crate::Command::Shutdown).is_ok());
        assert!(received.try_recv().is_err());
    }
}
