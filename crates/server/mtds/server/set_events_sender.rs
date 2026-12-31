use std::sync::PoisonError;

use crate::{EventSender, Server};

pub fn set_events_sender(server: &Server, sender: Option<EventSender>) {
    let mut slot = server.events.lock().unwrap_or_else(PoisonError::into_inner);
    *slot = sender;
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::set_events_sender;
    use crate::Server;

    #[test]
    fn test_usage() {
        let server = Server::from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        let (events, _receiver) = tokio::sync::mpsc::channel(1);
        set_events_sender(&server, Some(events));
        assert!(server.events_sender().is_some());
        set_events_sender(&server, None);
        assert!(server.events_sender().is_none());
    }
}
