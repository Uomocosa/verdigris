use std::sync::mpsc;

use crate::{Command, EventSender, GameThread};

#[cfg(not(target_family = "wasm"))]
pub fn from_spawn(code: String, events: EventSender) -> GameThread {
    let (to_thread, receiver) = mpsc::channel::<Command>();
    std::thread::spawn(move || GameThread::run_loop(&code, &receiver, &events));
    GameThread(to_thread)
}

#[cfg(target_family = "wasm")]
pub fn from_spawn(code: String, events: EventSender) -> GameThread {
    let _code = code;
    let _events = events;
    let (to_thread, receiver) = mpsc::channel::<Command>();
    drop(receiver);
    GameThread(to_thread)
}

#[cfg(test)]
mod tests {
    use crate::Command;

    use super::from_spawn;

    #[test]
    fn test_usage() {
        #[cfg(not(target_family = "wasm"))]
        let (events, mut received) = tokio::sync::mpsc::channel(1);
        #[cfg(target_family = "wasm")]
        let (events, mut received) = std::sync::mpsc::channel();
        let thread = from_spawn("TEST".to_owned(), events);
        assert!(thread.send(Command::Shutdown).is_ok());
        assert!(received.try_recv().is_err());
    }
}
