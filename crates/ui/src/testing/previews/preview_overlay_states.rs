use gpui::{App, AppContext as _, IntoElement as _};

use crate::settings;
use crate::testing::{PreviewBoardState, PreviewElement, engine_for_preview};
use crate::{BoardLayout, BoardMotion, BoardView, CardImageCache, MotionClock, View};

#[must_use]
pub fn preview_overlay_states() -> Vec<PreviewElement> {
    [
        (
            settings::DownloadMode::AsIPlay,
            "about panel open (as I play)",
            true,
            false,
            PreviewBoardState::Opening,
        ),
        (
            settings::DownloadMode::Never,
            "about panel open (never)",
            true,
            false,
            PreviewBoardState::Opening,
        ),
        (
            settings::DownloadMode::AsIPlay,
            "first run (as i play)",
            false,
            true,
            PreviewBoardState::Opening,
        ),
        (
            settings::DownloadMode::DecksNow,
            "first run (decks now)",
            false,
            true,
            PreviewBoardState::Opening,
        ),
    ]
    .into_iter()
    .map(
        |(download, label, is_about_open, is_first_run_open, state)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut preview_settings = settings::Settings::default();
                preview_settings.images.download = download;
                cx.set_global(preview_settings);
                cx.set_global(CardImageCache::offline());
                let mut engine = engine_for_preview(state);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open,
                        about_focus: None,
                        is_first_run_open,
                        first_run_download: download,
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        },
    )
    .collect()
}

#[cfg(test)]
mod tests {
    use super::preview_overlay_states;

    #[test]
    fn test_usage() {
        let states = preview_overlay_states();
        assert_eq!(states.len(), 4);
        assert_eq!(states[0].label, "about panel open (as I play)");
        assert_eq!(states[3].label, "first run (decks now)");
    }
}
