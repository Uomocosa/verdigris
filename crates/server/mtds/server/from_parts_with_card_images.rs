use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize};
use std::sync::{Arc, Mutex};

use crate::{CardImageDownloader, Lobby, Server};

pub fn from_parts_with_card_images(
    secret: String,
    page_dir: PathBuf,
    cards_dir: PathBuf,
    card_images: Arc<CardImageDownloader>,
) -> Server {
    card_images.start();
    Server {
        secret,
        page_dir,
        cards_dir,
        lobby: Arc::new(Lobby::empty()),
        connections: Arc::new(AtomicUsize::new(0)),
        stopping: Arc::new(AtomicBool::new(false)),
        events: Arc::new(Mutex::new(None)),
        next_connection_id: Arc::new(AtomicU64::new(0)),
        card_images,
    }
}

// no test_usage necessary
