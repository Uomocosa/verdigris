use gpui::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use gpui_platform::application;

mod board_view;
mod cards;
mod constants;
mod engine_host;
mod layout;
#[path = "../mtds/mod.rs"]
mod mtds;
mod snapshot;
#[cfg(test)]
mod testing;
mod views;

pub use board_view::BoardView;
pub use cards::{
    CardImageCache, CardImageKind, CardImageManifest, CardImageRequest, CardImageWorker,
    FetchedCardImage, FieldTileFace, FieldTilePicture, ImageFetchError, ImageReady,
    STACK_CARD_WIDTH, ScryfallImageSource, StackCard, TiltedImage,
};
pub use constants::{BEARS_IN_HAND, BEARS_IN_LIBRARY, FORESTS_IN_HAND, FORESTS_IN_LIBRARY};
pub use engine_host::EngineHost;
pub use layout::{BoardLayout, Corner, FieldRow, FieldSlot, Orientation};
pub use snapshot::{BoardSnapshot, CardSnapshot, CardVisibility, CounterSnapshot, PlayerSnapshot};

pub fn run() {
    application().run(|cx: &mut App| {
        cx.set_global(CardImageCache::from_environment().unwrap_or_else(CardImageCache::offline));
        views::Fonts::register(cx);
        let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
        let engine = EngineHost::new_two_player();
        let _window = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let mut view = BoardView::from(engine);
                    view.start_card_image_refresh(cx);
                    view
                })
            },
        );
        cx.activate(true);
    });
}
// no test_usage necessary
