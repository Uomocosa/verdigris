use crate::card_images;
#[cfg(not(target_family = "wasm"))]
use crate::card_images::{CardDownloadOutcome, CardImageManifest};

pub fn start(downloader: &card_images::CardImageDownloader) {
    #[cfg(target_family = "wasm")]
    let _ = downloader;
    #[cfg(not(target_family = "wasm"))]
    {
        let receiver = downloader.receiver.lock().ok().and_then(|mut slot| slot.take());
        let Some(receiver) = receiver else {
            return;
        };
        let cache_dir = downloader.cache_dir.clone();
        let source = Arc::clone(&downloader.source);
        let sleep = Arc::clone(&downloader.sleep);
        let pending = Arc::clone(&downloader.pending);
        let _spawned = std::thread::Builder::new()
            .name("verdigris-card-images".to_owned())
            .spawn(move || {
                let mut outage_logged = false;
                while let Ok(name) = receiver.recv() {
                    let mut manifest = CardImageManifest::from(cache_dir.as_path());
                    let outcome = card_images::CardImageDownloader::download_card(
                        cache_dir.as_path(),
                        &*source,
                        &sleep,
                        &mut manifest,
                        &name,
                    );
                    match outcome {
                        CardDownloadOutcome::Failed => {
                            if !outage_logged {
                                eprintln!(
                                    "verdigris-server: card pictures are unavailable ({name} could not be downloaded)"
                                );
                                outage_logged = true;
                            }
                        }
                        CardDownloadOutcome::Ready => {
                            outage_logged = false;
                        }
                        CardDownloadOutcome::NotFound | CardDownloadOutcome::Skipped => {}
                    }
                    if let Ok(mut pending) = pending.lock() {
                        pending.remove(&name);
                    }
                }
            });
    }
}

#[cfg(not(target_family = "wasm"))]
use std::sync::Arc;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use crate::card_images;
    use crate::card_images::traits::image_source::ImageSource;

    use super::start;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let downloads = Arc::new(Mutex::new(Vec::<String>::new()));
        let recorded = Arc::clone(&downloads);
        let source: Arc<dyn ImageSource> = Arc::new(move |name: &str| {
            recorded.lock().unwrap().push(name.to_owned());
            Ok(card_images::FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: None,
                printed: None,
                art_crop: b"art".to_vec(),
            })
        });
        let downloader = card_images::CardImageDownloader::new(
            dir.path().to_path_buf(),
            source,
            Arc::new(|_| {}),
        );
        start(&downloader);
        downloader.queue("Grizzly Bears");
        downloader.queue("Grizzly Bears");
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while downloader.is_queued("Grizzly Bears") && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(downloads.lock().unwrap().as_slice(), ["Grizzly Bears"]);
        assert_eq!(
            std::fs::read(dir.path().join("bears-id/art_crop.jpg")).unwrap(),
            b"art"
        );
        assert!(!downloader.is_queued("Grizzly Bears"));
    }
}
