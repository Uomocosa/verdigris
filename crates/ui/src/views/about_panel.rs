use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::settings;
use crate::views;

#[derive(IntoElement)]
pub struct AboutPanel {
    pub download: settings::DownloadMode,
    pub cache_path: Option<PathBuf>,
    pub on_download: views::DownloadModeHandler,
    pub on_clear_cache: views::ClickHandler,
}

#[atomic_delegates]
impl RenderOnce for AboutPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::rc::Rc;

    use gpui::{App, ClickEvent, IntoElement as _, Window};
    use lele_preview_core::scene::Kind;

    use crate::settings;
    use crate::testing;
    use crate::testing::PreviewElement;
    use crate::views;
    use crate::views::AboutPanel;

    #[test]
    fn about_panel_ui_png_preview() {
        let config = testing::preview_config(1280, 800);
        let on_download: views::DownloadModeHandler =
            Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {});
        let on_clear_cache: views::ClickHandler =
            Rc::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {});
        let cache_path = Some(PathBuf::from("/home/user/.cache/verdigris/cards"));
        let elements: Vec<PreviewElement> = [
            settings::DownloadMode::AsIPlay,
            settings::DownloadMode::Never,
        ]
        .into_iter()
        .map(|download| {
            let cache_path = cache_path.clone();
            let on_download = on_download.clone();
            let on_clear_cache = on_clear_cache.clone();
            PreviewElement {
                label: format!("{download:?}"),
                build: Box::new(move |_cx: &mut App| {
                    AboutPanel {
                        download,
                        cache_path: cache_path.clone(),
                        on_download: on_download.clone(),
                        on_clear_cache: on_clear_cache.clone(),
                    }
                    .into_any_element()
                }),
            }
        })
        .collect();
        let scene = testing::preview_scene("about_panel", Kind::Component, elements);
        scene.run(&config).expect("about panel PNG previews");
    }

    #[test]
    fn test_usage() {
        let panel = AboutPanel {
            download: settings::DownloadMode::AsIPlay,
            cache_path: None,
            on_download: Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {}),
            on_clear_cache: Rc::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {}),
        };
        assert_eq!(panel.download, settings::DownloadMode::AsIPlay);
        assert!(panel.cache_path.is_none());
    }
}
