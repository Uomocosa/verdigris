use std::sync::PoisonError;

use crate::{EventSender, Server};

pub fn events_sender(server: &Server) -> Option<EventSender> {
    let slot = server.events.lock().unwrap_or_else(PoisonError::into_inner);
    slot.clone()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::events_sender;
    use crate::Server;

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        assert!(events_sender(&server).is_none());
        let (events, _receiver) = tokio::sync::mpsc::channel(1);
        {
            let mut slot = server.events.lock().expect("events slot");
            *slot = Some(events);
        }
        assert!(events_sender(&server).is_some());
    }
}
