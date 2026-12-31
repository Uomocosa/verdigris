use gpui::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};
#[cfg(not(target_family = "wasm"))]
use gpui_platform::application;
#[cfg(target_family = "wasm")]
use gpui_platform::single_threaded_web as application;

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn web_start() {
    gpui_platform::web_init();
    run();
}

#[path = "__basic__/mod.rs"]
mod basic;
mod board_view;
mod cards;
mod constants;
mod layout;
mod motion;
#[path = "../mtds/mod.rs"]
mod mtds;
mod settings;
#[cfg(test)]
mod testing;
mod views;

pub use basic::constants::{LIST_LINE_HEIGHT, PORTRAIT_LIST_LINE_HEIGHT};
pub use board_view::BoardView;
pub use cards::{
    CardImageCache, CardImageKind, CardImageManifest, CardImageRequest, CardImageWorker,
    FetchedCardImage, ImageFetchError, ImageReady, PrintedCard, RemoteImageSource,
    STACK_CARD_WIDTH, ScryfallImageSource, StackCard, TiltedImage,
};
pub use layout::{BoardLayout, Corner, FieldRow, FieldSlot, Orientation};
pub use motion::{
    BoardMotion, FLIGHT_MAX_TOTAL_MS, FLIGHT_MS, FLIGHT_STAGGER_MS, FlightMotion, LIFE_MS,
    LifeMotion, MotionClock, MotionLayer, PULSE_MIN_STRENGTH, PULSE_MS, PULSE_STEP_MS, PULSE_STEPS,
    PileMember, PlacedCard, SLIDE_MS, SlideMember, SlideMotion, TAP_MS, TapMotion, ZoneKind,
};
pub use settings::Error as SettingsError;
pub use settings::{DownloadMode, ImageSettings, Settings, SettingsLoad};
pub use verdigris_server::EngineHost;
pub use verdigris_server::{BEARS_IN_HAND, BEARS_IN_LIBRARY, FORESTS_IN_HAND, FORESTS_IN_LIBRARY};
pub use verdigris_server::{
    CardView, CardVisibility, CounterSnapshot, MagicMatch, ManaCostSymbol, MoveKind, NumberedMove,
    PlayerView, View,
};

pub fn run() {
    application().run(|cx: &mut App| {
        let path = Settings::settings_path();
        let settings = match path.as_deref().map(Settings::load) {
            Some(SettingsLoad::Loaded(settings)) => settings,
            Some(SettingsLoad::Unreadable(settings, error)) => {
                eprintln!("warning: could not read settings: {error}; using defaults");
                settings
            }
            Some(SettingsLoad::Missing) | None => Settings::default(),
        };
        let is_first_run = path.is_some_and(|path| !path.exists());
        cx.set_global(settings.clone());
        let cache = CardImageCache::from_environment(settings.images.download)
            .unwrap_or_else(CardImageCache::offline);
        let mut board_view = BoardView::local_game();
        let names: Vec<String> = board_view
            .view
            .players
            .iter()
            .flat_map(|seat| seat.library.iter().chain(seat.hand.iter()))
            .map(|card| card.name().to_owned())
            .collect();
        cache.prefetch(&names);
        cx.set_global(cache);
        views::Fonts::register(cx);
        let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);
        let _window = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(move |cx| {
                    board_view.is_first_run_open = is_first_run;
                    board_view.start_card_image_refresh(cx);
                    board_view
                })
            },
        );
        cx.activate(true);
    });
}
// no test_usage necessary
