use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize};
use std::sync::{Arc, Mutex};

use crate::{Lobby, Server};

pub fn from_parts(secret: String, page_dir: PathBuf, cards_dir: PathBuf) -> Server {
    Server {
        secret,
        page_dir,
        cards_dir,
        lobby: Arc::new(Lobby::empty()),
        connections: Arc::new(AtomicUsize::new(0)),
        stopping: Arc::new(AtomicBool::new(false)),
        events: Arc::new(Mutex::new(None)),
        next_connection_id: Arc::new(AtomicU64::new(0)),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::from_parts;

    #[test]
    fn test_usage() {
        let server = from_parts(
            "s".to_owned(),
            PathBuf::from("page"),
            PathBuf::from("cards"),
        );
        assert_eq!(server.page_dir, PathBuf::from("page"));
        assert_eq!(server.cards_dir, PathBuf::from("cards"));
    }
}
