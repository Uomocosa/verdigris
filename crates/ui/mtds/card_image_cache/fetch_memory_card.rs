use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use crate::cards::{self, CardImageCache};

pub async fn fetch_memory_card(
    cache: CardImageCache,
    client: &Arc<dyn gpui::http_client::HttpClient>,
    source: cards::RemoteImageSource,
    name: String,
    pending: Arc<Mutex<BTreeSet<String>>>,
    finished: Arc<Mutex<BTreeSet<String>>>,
    background: gpui::BackgroundExecutor,
) {
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = (cache, client, source, name, pending, finished, background);
    }
    #[cfg(target_family = "wasm")]
    {
        for _attempt in 0..30_u32 {
            match source.fetch_picture(client, &name).await {
                Ok(bytes) if !bytes.is_empty() => {
                    let printed = source.fetch_printed(client, &name).await.ok();
                    cache.store_memory(&name, Arc::new(bytes), printed);
                    if let Ok(senders) = cache.ready.lock() {
                        for sender in senders.iter() {
                            let _ = sender.unbounded_send(cards::ImageReady {
                                name: name.clone(),
                                kind: cards::CardImageKind::ArtCrop,
                            });
                        }
                    }
                    if let Ok(mut done) = finished.lock() {
                        done.insert(name.clone());
                    }
                    if let Ok(mut waiting) = pending.lock() {
                        waiting.remove(&name);
                    }
                    return;
                }
                Err(cards::ImageFetchError::Status { status: 404, .. }) => {
                    if let Ok(mut done) = finished.lock() {
                        done.insert(name.clone());
                    }
                    if let Ok(mut waiting) = pending.lock() {
                        waiting.remove(&name);
                    }
                    return;
                }
                _ => {
                    background.timer(std::time::Duration::from_secs(1)).await;
                }
            }
        }
        if let Ok(mut waiting) = pending.lock() {
            waiting.remove(&name);
        }
    }
}

// no test_usage necessary
