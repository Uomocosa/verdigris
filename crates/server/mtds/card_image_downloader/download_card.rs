use std::path::Path;
#[cfg(not(target_family = "wasm"))]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(not(target_family = "wasm"))]
use crate::card_images;
use crate::card_images::traits::image_source::ImageSource;
use crate::card_images::{CardDownloadOutcome, CardImageManifest, Sleeper};

#[cfg(not(target_family = "wasm"))]
const REQUEST_SPACING_MS: u64 = 500;
#[cfg(not(target_family = "wasm"))]
const MAX_RETRY_AFTER_SECS: u64 = 60;

pub fn download_card(
    cache_dir: &Path,
    source: &dyn ImageSource,
    sleep: &Sleeper,
    manifest: &mut CardImageManifest,
    name: &str,
) -> CardDownloadOutcome {
    #[cfg(target_family = "wasm")]
    {
        let _ = (cache_dir, source, sleep, manifest, name);
        CardDownloadOutcome::Skipped
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let now_secs =
            || SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let write_image = |dir: &Path, file_name: &str, bytes: &[u8]| -> std::io::Result<()> {
            std::fs::create_dir_all(dir)?;
            let temp = dir.join(format!("{file_name}.tmp"));
            std::fs::write(&temp, bytes)?;
            std::fs::rename(temp, dir.join(file_name))
        };
        let now = now_secs();
        if manifest.is_blocked(name, now) {
            return CardDownloadOutcome::Skipped;
        }
        let known_id = manifest.names.get(name).cloned();
        let printed_only = known_id.is_some() && !manifest.has_printed(name);
        for attempt in 0..2_u32 {
            sleep(Duration::from_millis(REQUEST_SPACING_MS));
            let fetched = if printed_only {
                source.fetch_printed(name, known_id.as_deref().unwrap_or_default())
            } else {
                source.fetch(name)
            };
            match fetched {
                Ok(image) if printed_only => {
                    if Some(image.id.as_str()) == known_id.as_deref()
                        && let Some(printed) = &image.printed
                    {
                        manifest.record_printed(name, printed);
                        manifest.save(cache_dir);
                        return CardDownloadOutcome::Ready;
                    }
                    return CardDownloadOutcome::Skipped;
                }
                Ok(image) => {
                    let dir = cache_dir.join(&image.id);
                    if write_image(&dir, "art_crop.jpg", &image.art_crop).is_ok() {
                        manifest.record_fetch(name, &image, now_secs());
                        manifest.save(cache_dir);
                        return CardDownloadOutcome::Ready;
                    }
                    manifest.record_failure(name, now_secs());
                    manifest.save(cache_dir);
                    return CardDownloadOutcome::Failed;
                }
                Err(card_images::ImageFetchError::Status { status: 404, .. }) => {
                    manifest.record_not_found(name, now_secs());
                    manifest.save(cache_dir);
                    return CardDownloadOutcome::NotFound;
                }
                Err(card_images::ImageFetchError::Status {
                    status: 429,
                    retry_after_secs,
                }) => {
                    let secs = retry_after_secs.unwrap_or(1).min(MAX_RETRY_AFTER_SECS);
                    sleep(Duration::from_secs(secs));
                    if attempt == 1 {
                        manifest.record_failure(name, now);
                        manifest.save(cache_dir);
                        return CardDownloadOutcome::Failed;
                    }
                }
                Err(_) => {
                    manifest.record_failure(name, now);
                    manifest.save(cache_dir);
                    return CardDownloadOutcome::Failed;
                }
            }
        }
        CardDownloadOutcome::Failed
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use crate::card_images::traits::image_source::ImageSource;
    use crate::card_images::{self, CardImageManifest, Sleeper};

    use super::download_card;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn ImageSource> = Arc::new(|_name: &str| {
            Ok(card_images::FetchedCardImage {
                id: "bears-id".to_owned(),
                artist: None,
                printed: None,
                art_crop: b"art".to_vec(),
            })
        });
        let sleeps: Sleeper = Arc::new(|_| {});
        let mut manifest = CardImageManifest::default();
        let outcome = download_card(
            dir.path(),
            &*source,
            &sleeps,
            &mut manifest,
            "Grizzly Bears",
        );
        assert_eq!(outcome, card_images::CardDownloadOutcome::Ready);
        assert_eq!(
            std::fs::read(dir.path().join("bears-id/art_crop.jpg")).unwrap(),
            b"art"
        );
    }

    #[test]
    fn failing_source_records_a_failure_without_a_picture() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn ImageSource> =
            Arc::new(|_name: &str| Err(card_images::ImageFetchError::Unavailable));
        let sleeps: Sleeper = Arc::new(|_| {});
        let mut manifest = CardImageManifest::default();
        let outcome = download_card(
            dir.path(),
            &*source,
            &sleeps,
            &mut manifest,
            "Grizzly Bears",
        );
        assert_eq!(outcome, card_images::CardDownloadOutcome::Failed);
        assert!(manifest.is_blocked("Grizzly Bears", 0));
        assert!(!dir.path().join("manifest.json").exists() || manifest.names.is_empty());
    }

    #[test]
    fn rate_limit_retry_is_capped_at_60_seconds() {
        let dir = tempfile::tempdir().unwrap();
        let attempts = Arc::new(Mutex::new(0));
        let counter = Arc::clone(&attempts);
        let source: Arc<dyn ImageSource> = Arc::new(move |_name: &str| {
            let mut count = counter.lock().unwrap();
            *count += 1;
            if *count == 1 {
                Err(card_images::ImageFetchError::Status {
                    status: 429,
                    retry_after_secs: Some(120),
                })
            } else {
                Ok(card_images::FetchedCardImage {
                    id: "bears-id".to_owned(),
                    artist: None,
                    printed: None,
                    art_crop: Vec::new(),
                })
            }
        });
        let sleeps = Arc::new(Mutex::new(Vec::<Duration>::new()));
        let recorder = Arc::clone(&sleeps);
        let sleeper: Sleeper = Arc::new(move |duration| recorder.lock().unwrap().push(duration));
        let mut manifest = CardImageManifest::default();
        let outcome = download_card(
            dir.path(),
            &*source,
            &sleeper,
            &mut manifest,
            "Grizzly Bears",
        );
        assert_eq!(outcome, card_images::CardDownloadOutcome::Ready);
        assert!(sleeps.lock().unwrap().contains(&Duration::from_secs(60)));
        assert!(sleeps.lock().unwrap().contains(&Duration::from_millis(500)));
    }

    #[test]
    fn not_found_is_recorded_as_negative() {
        let dir = tempfile::tempdir().unwrap();
        let source: Arc<dyn ImageSource> = Arc::new(|_name: &str| {
            Err(card_images::ImageFetchError::Status {
                status: 404,
                retry_after_secs: None,
            })
        });
        let sleeps: Sleeper = Arc::new(|_| {});
        let mut manifest = CardImageManifest::default();
        let outcome = download_card(dir.path(), &*source, &sleeps, &mut manifest, "Unknown");
        assert_eq!(outcome, card_images::CardDownloadOutcome::NotFound);
        assert!(manifest.is_negative("Unknown", 0));
    }
}
