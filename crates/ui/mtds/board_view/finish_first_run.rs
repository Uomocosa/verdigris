use gpui::Context;

use crate::{BoardView, cards, settings};

pub fn finish_first_run(
    view: &BoardView,
    mode: settings::DownloadMode,
    cx: &mut Context<BoardView>,
) {
    let mut updated = if cx.has_global::<settings::Settings>() {
        cx.global::<settings::Settings>().clone()
    } else {
        settings::Settings::default()
    };
    updated.images.download = mode;
    if let Some(path) = settings::Settings::settings_path()
        && let Err(error) = updated.save(&path)
    {
        eprintln!("warning: could not save settings: {error}");
    }
    cx.set_global(updated);
    if cx.has_global::<cards::CardImageCache>() {
        let cache = cx.global_mut::<cards::CardImageCache>();
        cache.download = mode;
        if mode == settings::DownloadMode::DecksNow {
            let names: Vec<String> = view
                .snapshot
                .players
                .iter()
                .flat_map(|seat| seat.library.iter().chain(seat.hand.iter()))
                .map(|card| card.name().to_owned())
                .collect();
            cache.prefetch(&names);
        }
    }
}

// no test_usage necessary
