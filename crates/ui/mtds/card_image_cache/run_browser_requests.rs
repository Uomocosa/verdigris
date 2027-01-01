#[cfg(target_family = "wasm")]
use std::collections::BTreeSet;
use std::sync::Arc;
#[cfg(target_family = "wasm")]
use std::sync::Mutex;

#[cfg(target_family = "wasm")]
use futures::StreamExt as _;
use futures::channel::mpsc::UnboundedReceiver;

#[cfg(target_family = "wasm")]
use crate::Session;
use crate::cards::{self, CardImageCache};

pub async fn run_browser_requests(
    cache: &CardImageCache,
    mut requests: UnboundedReceiver<cards::CardImageRequest>,
    client: Arc<dyn gpui::http_client::HttpClient>,
    background: gpui::BackgroundExecutor,
) {
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = (cache, &mut requests, client, background);
    }
    #[cfg(target_family = "wasm")]
    {
        let pending = Arc::new(Mutex::new(BTreeSet::<String>::new()));
        let finished = Arc::new(Mutex::new(BTreeSet::<String>::new()));
        while let Some(request) = requests.next().await {
            let name = request.as_str().to_owned();
            let already = {
                let mut waiting = pending.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let is_finished = finished
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .contains(&name);
                is_finished || !waiting.insert(name.clone())
            };
            if already {
                continue;
            }
            let task_cache = cache.clone();
            let task_client = Arc::clone(&client);
            let task_source = Session::with_global(|session| {
                if session.base.is_empty() {
                    cards::RemoteImageSource::relative()
                } else {
                    cards::RemoteImageSource::with_base_url(format!(
                        "{}/cards/by-name/",
                        session.base.trim_end_matches('/')
                    ))
                }
            });
            let task_pending = Arc::clone(&pending);
            let task_finished = Arc::clone(&finished);
            let task_background = background.clone();
            background
                .spawn(async move {
                    CardImageCache::fetch_memory_card(
                        task_cache,
                        &task_client,
                        task_source,
                        name,
                        task_pending,
                        task_finished,
                        task_background,
                    )
                    .await;
                })
                .detach();
        }
    }
}

// no test_usage necessary
