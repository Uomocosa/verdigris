use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures::StreamExt as _;

use crate::cards;

const REQUEST_SPACING_MS: u64 = 500;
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
            let known_id = manifest.names.get(name.as_str()).cloned();
            let printed_only = known_id.is_some() && !manifest.has_printed(&name);
            for attempt in 0..2 {
                (worker.sleep)(Duration::from_millis(REQUEST_SPACING_MS));
                let fetched = if printed_only {
                    worker.source.fetch_printed(&name, known_id.as_deref().unwrap_or_default())
                } else {
                    worker.source.fetch(&name)
                };
                match fetched {
                    Ok(image) if printed_only => {
                        if Some(image.id.as_str()) == known_id.as_deref()
                            && let Some(printed) = &image.printed
                        {
                            manifest.record_printed(&name, printed);
                            manifest.save(&worker.cache_dir);
                            notify(&name);
                        }
                        break;
                    }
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
                printed: None,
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

        let first = futures::executor::block_on(ready_receiver.next()).unwrap();
        let second = futures::executor::block_on(ready_receiver.next()).unwrap();
        let normal = dir.path().join("grizzly-bears-id/normal.jpg");
        let art_crop = dir.path().join("grizzly-bears-id/art_crop.jpg");
        assert_eq!(fs::read(&normal).unwrap(), b"Grizzly Bears");
        assert_eq!(fs::read(&art_crop).unwrap(), b"art");
        assert_eq!(first.name, "Grizzly Bears");
        assert_eq!(second.kind, cards::CardImageKind::ArtCrop);
    }

    #[test]
    fn spaces_requests_by_at_least_500ms() {
        let dir = tempfile::tempdir().unwrap();
        let (request_sender, requests) = unbounded();
        let (ready_sender, _ready_receiver) = unbounded();
        let (slept_sender, mut slept_receiver) = unbounded();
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
            Arc::new(move |duration| {
                recorder.lock().unwrap().push(duration);
                let _ = slept_sender.unbounded_send(());
            }),
        );
        start(worker);
        request_sender.unbounded_send(cards::CardImageRequest("Unknown Card".to_owned())).unwrap();
        futures::executor::block_on(slept_receiver.next()).unwrap();
        assert!(sleeps.lock().unwrap().contains(&Duration::from_millis(500)));
    }

    #[test]
    fn rate_limit_retry_is_capped_at_60_seconds() {
        let dir = tempfile::tempdir().unwrap();
        let (request_sender, requests) = unbounded();
        let (ready_sender, mut ready_receiver) = unbounded();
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
                    printed: None,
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
        futures::executor::block_on(ready_receiver.next()).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        let normal = dir.path().join("bears-id/normal.jpg");
        assert!(normal.exists());
        assert!(sleeps.lock().unwrap().contains(&Duration::from_secs(60)));
    }

    #[test]
    fn fetched_printed_data_is_saved_with_the_pictures() {
        fn sample_printed() -> cards::PrintedCard {
            cards::PrintedCard {
                oracle_text: "Vanilla.".to_owned(),
                flavor_text: None,
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let (request_sender, requests) = unbounded();
        let (ready_sender, mut ready_receiver) = unbounded();
        let source: Arc<dyn ImageSource> = Arc::new(|_name: &str| {
            Ok(cards::FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                printed: Some(sample_printed()),
                normal: b"normal".to_vec(),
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
        start(worker);
        request_sender.unbounded_send(cards::CardImageRequest("Grizzly Bears".to_owned())).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        let manifest = cards::CardImageManifest::from(dir.path());
        assert_eq!(
            manifest.printed_for("Grizzly Bears"),
            Some(sample_printed())
        );
    }

    #[test]
    fn old_cache_entry_is_refilled_with_printed_data_only() {
        fn sample_printed() -> cards::PrintedCard {
            cards::PrintedCard {
                oracle_text: "Vanilla.".to_owned(),
                flavor_text: None,
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let image_dir = dir.path().join("bears-id");
        fs::create_dir_all(&image_dir).unwrap();
        fs::write(image_dir.join("normal.jpg"), b"old normal").unwrap();
        fs::write(image_dir.join("art_crop.jpg"), b"old art").unwrap();
        let mut manifest = cards::CardImageManifest::default();
        let old_image = cards::FetchedCardImage {
            id: "bears-id".to_owned(),
            artist: None,
            printed: None,
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        manifest.record_fetch("Grizzly Bears", &old_image, 0);
        manifest.save(dir.path());
        let (request_sender, requests) = unbounded();
        let (ready_sender, mut ready_receiver) = unbounded();
        let source: Arc<dyn ImageSource> = Arc::new(|_name: &str| {
            Ok(cards::FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                printed: Some(sample_printed()),
                normal: b"new normal".to_vec(),
                art_crop: b"new art".to_vec(),
            })
        });
        let worker = cards::CardImageWorker::new(
            dir.path().to_path_buf(),
            source,
            requests,
            Arc::new(Mutex::new(vec![ready_sender])),
            Arc::new(|_| {}),
        );
        start(worker);
        request_sender.unbounded_send(cards::CardImageRequest("Grizzly Bears".to_owned())).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        assert_eq!(
            fs::read(image_dir.join("normal.jpg")).unwrap(),
            b"old normal"
        );
        assert_eq!(
            fs::read(image_dir.join("art_crop.jpg")).unwrap(),
            b"old art"
        );
        let manifest = cards::CardImageManifest::from(dir.path());
        assert_eq!(
            manifest.printed_for("Grizzly Bears"),
            Some(sample_printed())
        );
    }

    #[test]
    fn refill_passes_the_known_id_to_the_source() {
        fn sample_printed() -> cards::PrintedCard {
            cards::PrintedCard {
                oracle_text: "Vanilla.".to_owned(),
                flavor_text: None,
                collector_number: "268".to_owned(),
                set_code: "10e".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2007,
                set_symbol_svg: None,
            }
        }
        struct FakeSource {
            calls: Arc<Mutex<Vec<(String, String)>>>,
            printed: cards::PrintedCard,
        }
        impl ImageSource for FakeSource {
            fn fetch(
                &self,
                _name: &str,
            ) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {
                Ok(cards::FetchedCardImage {
                    id: "other-id".to_owned(),
                    artist: None,
                    printed: None,
                    normal: Vec::new(),
                    art_crop: Vec::new(),
                })
            }
            fn fetch_printed(
                &self,
                name: &str,
                id: &str,
            ) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {
                self.calls.lock().unwrap().push((name.to_owned(), id.to_owned()));
                Ok(cards::FetchedCardImage {
                    id: "bears-id".to_owned(),
                    artist: self.printed.artist.clone(),
                    printed: Some(self.printed.clone()),
                    normal: Vec::new(),
                    art_crop: Vec::new(),
                })
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut manifest = cards::CardImageManifest::default();
        let old_image = cards::FetchedCardImage {
            id: "bears-id".to_owned(),
            artist: None,
            printed: None,
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        manifest.record_fetch("Grizzly Bears", &old_image, 0);
        manifest.save(dir.path());
        let calls = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&calls);
        let source: Arc<dyn ImageSource> = Arc::new(FakeSource {
            calls: recorded,
            printed: sample_printed(),
        });
        let (request_sender, requests) = unbounded();
        let (ready_sender, mut ready_receiver) = unbounded();
        let worker = cards::CardImageWorker::new(
            dir.path().to_path_buf(),
            source,
            requests,
            Arc::new(Mutex::new(vec![ready_sender])),
            Arc::new(|_| {}),
        );
        start(worker);
        request_sender.unbounded_send(cards::CardImageRequest("Grizzly Bears".to_owned())).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        assert_eq!(
            calls.lock().unwrap().as_slice(),
            [("Grizzly Bears".to_owned(), "bears-id".to_owned())]
        );
        let manifest = cards::CardImageManifest::from(dir.path());
        assert_eq!(
            manifest.printed_for("Grizzly Bears"),
            Some(sample_printed())
        );
    }

    #[test]
    fn refill_of_another_printing_is_not_recorded() {
        fn sample_printed() -> cards::PrintedCard {
            cards::PrintedCard {
                oracle_text: "Some other printing.".to_owned(),
                flavor_text: None,
                collector_number: "999".to_owned(),
                set_code: "xxx".to_owned(),
                rarity: "rare".to_owned(),
                artist: Some("Someone Else".to_owned()),
                year: 2099,
                set_symbol_svg: None,
            }
        }
        struct FakeSource {
            printed: cards::PrintedCard,
        }
        impl ImageSource for FakeSource {
            fn fetch(&self, name: &str) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {
                Ok(cards::FetchedCardImage {
                    id: "sentinel-id".to_owned(),
                    artist: None,
                    printed: None,
                    normal: name.as_bytes().to_vec(),
                    art_crop: b"art".to_vec(),
                })
            }
            fn fetch_printed(
                &self,
                _name: &str,
                _id: &str,
            ) -> Result<cards::FetchedCardImage, cards::ImageFetchError> {
                Ok(cards::FetchedCardImage {
                    id: "other-id".to_owned(),
                    artist: self.printed.artist.clone(),
                    printed: Some(self.printed.clone()),
                    normal: Vec::new(),
                    art_crop: Vec::new(),
                })
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let image_dir = dir.path().join("bears-id");
        fs::create_dir_all(&image_dir).unwrap();
        fs::write(image_dir.join("normal.jpg"), b"old normal").unwrap();
        fs::write(image_dir.join("art_crop.jpg"), b"old art").unwrap();
        let mut manifest = cards::CardImageManifest::default();
        let old_image = cards::FetchedCardImage {
            id: "bears-id".to_owned(),
            artist: None,
            printed: None,
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        manifest.record_fetch("Grizzly Bears", &old_image, 0);
        manifest.save(dir.path());
        let source: Arc<dyn ImageSource> = Arc::new(FakeSource {
            printed: sample_printed(),
        });
        let (request_sender, requests) = unbounded();
        let (ready_sender, mut ready_receiver) = unbounded();
        let worker = cards::CardImageWorker::new(
            dir.path().to_path_buf(),
            source,
            requests,
            Arc::new(Mutex::new(vec![ready_sender])),
            Arc::new(|_| {}),
        );
        start(worker);
        request_sender.unbounded_send(cards::CardImageRequest("Grizzly Bears".to_owned())).unwrap();
        request_sender.unbounded_send(cards::CardImageRequest("Sentinel Card".to_owned())).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        futures::executor::block_on(ready_receiver.next()).unwrap();
        assert_eq!(
            fs::read(image_dir.join("normal.jpg")).unwrap(),
            b"old normal"
        );
        assert_eq!(
            fs::read(image_dir.join("art_crop.jpg")).unwrap(),
            b"old art"
        );
        let manifest = cards::CardImageManifest::from(dir.path());
        assert_eq!(manifest.printed_for("Grizzly Bears"), None);
    }
}
