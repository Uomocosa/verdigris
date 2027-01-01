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

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_start(base: String, link_code: String, stored_seat: String, now_ms: f64) {
    let stored: Option<StoredSeat> = serde_json::from_str(&stored_seat).ok();
    let link_code = if link_code.is_empty() {
        None
    } else {
        Some(link_code)
    };
    Session::with_global(|session| {
        session.start(base, link_code, stored.as_ref(), now_ms as u64);
    });
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_socket_opened(now_ms: f64) {
    Session::with_global(|session| session.socket_opened(now_ms as u64));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_socket_message(bytes: Vec<u8>, now_ms: f64) {
    Session::with_global(|session| session.handle_bytes(&bytes, now_ms as u64));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_socket_closed(now_ms: f64) {
    Session::with_global(|session| session.socket_closed(now_ms as u64));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_tick(now_ms: f64) {
    Session::with_global(|session| session.tick(now_ms as u64));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_poll() -> String {
    Session::with_global(|session| session.ui_json())
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_take_outgoing() -> Vec<u8> {
    Session::with_global(|session| match session.take_outgoing() {
        Some(message) => message.to_bytes(),
        None => Vec::new(),
    })
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_choose_format(index: u32) {
    let format = if index == 1 {
        verdigris_server::GameFormat::CommanderOneVsOne
    } else {
        verdigris_server::GameFormat::OneVsOne
    };
    Session::with_global(|session| session.choose_format(format));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_choose_deck(name: String) {
    Session::with_global(|session| session.choose_deck(name));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_create_game() {
    Session::with_global(|session| session.create_game());
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_join_game(code: String) {
    Session::with_global(|session| session.join_game(code));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_back() {
    Session::with_global(|session| session.back());
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_copy_link(now_ms: f64) {
    Session::with_global(|session| session.copy_link(now_ms as u64));
    Session::with_global(|session| session.notify_board());
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn online_copy_failed() {
    Session::with_global(|session| session.copy_failed());
    Session::with_global(|session| session.notify_board());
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
mod online;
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
pub use online::{PageElement, Screen as OnlineScreen, Session, StoredSeat};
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
        #[cfg(target_family = "wasm")]
        let mut board_view = BoardView::online_board();
        #[cfg(not(target_family = "wasm"))]
        let mut board_view = BoardView::local_game();
        #[cfg(not(target_family = "wasm"))]
        {
            let names: Vec<String> = board_view
                .view
                .players
                .iter()
                .flat_map(|seat| seat.library.iter().chain(seat.hand.iter()))
                .map(|card| card.name().to_owned())
                .collect();
            cache.prefetch(&names);
        }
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
                    board_view.start_online_notify(cx);
                    board_view
                })
            },
        );
        cx.activate(true);
    });
}
// no test_usage necessary
