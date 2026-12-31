use futures::StreamExt as _;
use gpui::{App, AsyncApp, Context, WeakEntity};

use crate::BoardView;
use crate::cards;

pub fn start_card_image_refresh(_view: &mut BoardView, cx: &Context<BoardView>) {
    let cache = cx.global::<cards::CardImageCache>().clone();
    #[cfg(target_family = "wasm")]
    if cache.requests.is_none() {
        let (sender, receiver) = futures::channel::mpsc::unbounded();
        let mut browser_cache = cache.clone();
        browser_cache.requests = Some(sender);
        cx.spawn(
            async move |_this: WeakEntity<BoardView>, browser_cx: &mut AsyncApp| {
                browser_cx.update(|app: &mut App| app.set_global(browser_cache.clone()));
                let client: std::sync::Arc<dyn gpui::http_client::HttpClient> = std::sync::Arc::new(
                    gpui_web::FetchHttpClient::new(browser_cx.foreground_executor().to_send()),
                );
                let background = browser_cx.background_executor().clone();
                browser_cache.run_browser_requests(receiver, client, background).await;
            },
        )
        .detach();
    }
    let mut ready = cache.subscribe();
    cx.spawn(
        async move |this: WeakEntity<BoardView>, cx: &mut AsyncApp| {
            while let Some(image) = ready.next().await {
                cache.apply_ready(image);
                cx.update(|app: &mut App| {
                    let _ = this.update(app, |_view, view_cx| view_cx.notify());
                });
            }
        },
    )
    .detach();
}

// no test_usage necessary
