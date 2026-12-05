use futures::StreamExt as _;
use gpui::{App, AsyncApp, Context, WeakEntity};

use crate::BoardView;
use crate::cards;

pub fn start_card_image_refresh(_view: &mut BoardView, cx: &Context<BoardView>) {
    let mut ready = cx.global::<cards::CardImageCache>().subscribe();
    cx.spawn(
        async move |this: WeakEntity<BoardView>, cx: &mut AsyncApp| {
            while let Some(_image) = ready.next().await {
                cx.update(|app: &mut App| {
                    let _ = this.update(app, |_view, view_cx| view_cx.notify());
                });
            }
        },
    )
    .detach();
}

// no test_usage necessary
