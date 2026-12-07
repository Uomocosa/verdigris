use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, rgba,
};

use crate::constants;
use crate::views;
use crate::{BoardView, cards, settings};

pub fn about_overlay(
    view: &BoardView,
    cx: &Context<BoardView>,
    handlers: &views::AboutHandlers,
) -> Option<AnyElement> {
    if !view.is_about_open {
        return None;
    }
    let download = if cx.has_global::<settings::Settings>() {
        cx.global::<settings::Settings>().images.download
    } else {
        settings::DownloadMode::default()
    };
    let cache_path = if cx.has_global::<cards::CardImageCache>() {
        cx.global::<cards::CardImageCache>().cache_dir.clone()
    } else {
        None
    };
    let on_close = handlers.close.clone();
    Some(
        div()
            .id("about-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(constants::WIN_OVERLAY))
            .on_click(
                move |event: &ClickEvent, window: &mut gpui::Window, cx: &mut gpui::App| {
                    on_close(event, window, cx);
                },
            )
            .child(views::AboutPanel {
                download,
                cache_path,
                on_download: handlers.download.clone(),
                on_clear_cache: handlers.clear_cache.clone(),
            })
            .into_any_element(),
    )
}

// no test_usage necessary
