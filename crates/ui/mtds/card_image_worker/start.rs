use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures::StreamExt as _;

use crate::cards;

const REQUEST_SPACING_MS: u64 = 100;
const MAX_RETRY_AFTER_SECS: u64 = 60;

pub fn start(mut worker: cards::CardImageWorker) {
    let _ = std::thread::Builder::new().name("verdigris-card-images".to_owned()).spawn(move || {
        let mut manifest = cards::CardImageManifest::from(worker.cache_dir.as_path());
        let write_image = |dir: &Path, file_name: &str, bytes: &[u8]| -> std::io::Result<()> {
            fs::create_dir_all(dir)?;
            let temp = dir.join(format!("{file_name}.tmp"));
            fs::write(&temp, bytes)?;
            fs::rename(temp, dir.join(file_name))
        };
        let notify = |name: &str| {
            if let Ok(senders) = worker.ready.lock() {
                for sender in senders.iter() {
                    for kind in [cards::CardImageKind::Normal, cards::CardImageKind::ArtCrop] {
                        let _ = sender.unbounded_send(cards::ImageReady {
                            name: name.to_owned(),
                            kind,
                        });
                    }
                }
            }
        };
        while let Some(request) = futures::executor::block_on(worker.requests.next()) {
            let name = request.as_str().to_owned();
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
            if manifest.is_blocked(&name, now) {
                continue;
            }
            for attempt in 0..2 {
                (worker.sleep)(Duration::from_millis(REQUEST_SPACING_MS));
                match worker.source.fetch(&name) {
                    Ok(image) => {
                        let dir = worker.cache_dir.join(&image.id);
                        let normal = write_image(&dir, "normal.jpg", &image.normal);
                        let art_crop = write_image(&dir, "art_crop.jpg", &image.art_crop);
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs();
                        if normal.is_ok() && art_crop.is_ok() {
                            manifest.record_fetch(&name, &image, now);
                            manifest.save(&worker.cache_dir);
                            notify(&name);
                        } else {
                            manifest.record_failure(&name, now);
                            manifest.save(&worker.cache_dir);
                        }
                        break;
                    }
                    Err(cards::ImageFetchError::Status { status: 404, .. }) => {
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs();
                        manifest.record_not_found(&name, now);
                        manifest.save(&worker.cache_dir);
                        break;
                    }
                    Err(cards::ImageFetchError::Status {
                        status: 429,
                        retry_after_secs,
                    }) => {
                        let secs = retry_after_secs.unwrap_or(1).min(MAX_RETRY_AFTER_SECS);
                        (worker.sleep)(Duration::from_secs(secs));
                        if attempt == 1 {
                            manifest.record_failure(&name, now);
                            manifest.save(&worker.cache_dir);
                        }
                    }
                    Err(_) => {
                        manifest.record_failure(&name, now);
                        manifest.save(&worker.cache_dir);
                        break;
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use futures::StreamExt as _;
    use futures::channel::mpsc::unbounded;

    use crate::cards;
    use crate::cards::traits::image_source::ImageSource;

    use super::start;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let (request_sender, requests) = unbounded();
        let (ready_sender, mut ready_receiver) = unbounded();
        let source: Arc<dyn ImageSource> = Arc::new(|name: &str| {
            Ok(cards::FetchedCardImage {
                id: "grizzly-bears-id".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                normal: name.as_bytes().to_vec(),
                art_crop: b"art".to_vec(),
            })
        });
        let worker = cards::CardImageWorker::new(
            dir.path().to_path_buf(),
            source,
            requests,
            Arc::new(Mutex::new(vec![ready_sender])),
            Arc::new(|_| {}),
        );
        let worker_dir = worker.cache_dir.clone();
        start(worker);
        assert_eq!(worker_dir, dir.path());
        request_sender.unbounded_send(cards::CardImageRequest("Grizzly Bears".to_owned())).unwrap();

        let normal = dir.path().join("grizzly-bears-id/normal.jpg");
        let art_crop = dir.path().join("grizzly-bears-id/art_crop.jpg");
        for _ in 0..100 {
            if normal.exists() && art_crop.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(fs::read(&normal).unwrap(), b"Grizzly Bears");
        assert_eq!(fs::read(&art_crop).unwrap(), b"art");
        let first = futures::executor::block_on(ready_receiver.next()).unwrap();
        let second = futures::executor::block_on(ready_receiver.next()).unwrap();
        assert_eq!(first.name, "Grizzly Bears");
        assert_eq!(second.kind, cards::CardImageKind::ArtCrop);
    }

    #[test]
    fn spaces_requests_by_at_least_100ms() {
        let dir = tempfile::tempdir().unwrap();
        let (request_sender, requests) = unbounded();
        let (ready_sender, _ready_receiver) = unbounded();
        let source: Arc<dyn ImageSource> = Arc::new(|_name: &str| {
            Err(cards::ImageFetchError::Status {
                status: 404,
                retry_after_secs: None,
            })
        });
        let sleeps = Arc::new(Mutex::new(Vec::new()));
        let recorder = Arc::clone(&sleeps);
        let worker = cards::CardImageWorker::new(
            dir.path().to_path_buf(),
            source,
            requests,
            Arc::new(Mutex::new(vec![ready_sender])),
            Arc::new(move |duration| recorder.lock().unwrap().push(duration)),
        );
        start(worker);
        request_sender.unbounded_send(cards::CardImageRequest("Unknown Card".to_owned())).unwrap();
        for _ in 0..100 {
            if !sleeps.lock().unwrap().is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(sleeps.lock().unwrap().contains(&Duration::from_millis(100)));
    }

    #[test]
    fn rate_limit_retry_is_capped_at_60_seconds() {
        let dir = tempfile::tempdir().unwrap();
        let (request_sender, requests) = unbounded();
        let (ready_sender, _ready_receiver) = unbounded();
        let attempts = Arc::new(Mutex::new(0));
        let counter = Arc::clone(&attempts);
        let source: Arc<dyn ImageSource> = Arc::new(move |_name: &str| {
            let mut count = counter.lock().unwrap();
            *count += 1;
            if *count == 1 {
                Err(cards::ImageFetchError::Status {
                    status: 429,
                    retry_after_secs: Some(120),
                })
            } else {
                Ok(cards::FetchedCardImage {
                    id: "bears-id".to_owned(),
                    artist: None,
                    normal: Vec::new(),
                    art_crop: Vec::new(),
                })
            }
        });
        let sleeps = Arc::new(Mutex::new(Vec::new()));
        let recorder = Arc::clone(&sleeps);
        let worker = cards::CardImageWorker::new(
            dir.path().to_path_buf(),
            source,
            requests,
            Arc::new(Mutex::new(vec![ready_sender])),
            Arc::new(move |duration| recorder.lock().unwrap().push(duration)),
        );
        start(worker);
        request_sender.unbounded_send(cards::CardImageRequest("Grizzly Bears".to_owned())).unwrap();
        let normal = dir.path().join("bears-id/normal.jpg");
        for _ in 0..100 {
            if normal.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(normal.exists());
        assert!(sleeps.lock().unwrap().contains(&Duration::from_secs(60)));
    }
}
