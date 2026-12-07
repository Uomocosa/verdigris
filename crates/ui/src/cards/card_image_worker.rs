use std::path::PathBuf;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use futures::channel::mpsc::UnboundedReceiver;

use crate::cards;

mod worker_types {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use futures::channel::mpsc::UnboundedSender;
    use thiserror::Error;

    use crate::cards;

    #[derive(Debug, Error)]
    pub enum ImageFetchError {
        #[error("image request failed")]
        Request {
            #[source]
            source: reqwest::Error,
        },
        #[error("image metadata was not valid JSON")]
        Json {
            #[source]
            source: serde_json::Error,
        },
        #[error("Scryfall returned status {status}")]
        Status {
            status: u16,
            retry_after_secs: Option<u64>,
        },
        #[error("no image URIs for {name}")]
        MissingImages { name: String },
    }

    pub struct FetchedCardImage {
        pub id: String,
        pub artist: Option<String>,
        pub normal: Vec<u8>,
        pub art_crop: Vec<u8>,
    }

    pub type ReadySenders = Arc<Mutex<Vec<UnboundedSender<cards::ImageReady>>>>;

    pub type Sleeper = Arc<dyn Fn(Duration) + Send + Sync>;
}

pub use worker_types::{FetchedCardImage, ImageFetchError, ReadySenders, Sleeper};

pub struct CardImageWorker {
    pub(crate) cache_dir: PathBuf,
    pub(crate) source: Arc<dyn cards::traits::image_source::ImageSource>,
    pub(crate) requests: UnboundedReceiver<cards::CardImageRequest>,
    pub(crate) ready: ReadySenders,
    pub(crate) sleep: Sleeper,
}

impl CardImageWorker {
    pub fn new(
        cache_dir: PathBuf,
        source: Arc<dyn cards::traits::image_source::ImageSource>,
        requests: UnboundedReceiver<cards::CardImageRequest>,
        ready: ReadySenders,
        sleep: Sleeper,
    ) -> Self {
        Self {
            cache_dir,
            source,
            requests,
            ready,
            sleep,
        }
    }
}

#[atomic_delegates]
impl CardImageWorker {
    pub fn start(worker: Self) {}
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use futures::channel::mpsc::unbounded;

    use crate::cards;
    use crate::cards::traits::image_source::ImageSource;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn ImageSource> = Arc::new(|name: &str| {
            Ok(cards::FetchedCardImage {
                id: name.to_owned(),
                artist: None,
                normal: Vec::new(),
                art_crop: Vec::new(),
            })
        });
        let (_sender, requests) = unbounded();
        let (ready_sender, _ready_receiver) = unbounded();
        let worker = cards::CardImageWorker::new(
            dir.path().to_path_buf(),
            source,
            requests,
            Arc::new(Mutex::new(vec![ready_sender])),
            Arc::new(|_| {}),
        );
        assert_eq!(worker.cache_dir, dir.path());
    }
}
