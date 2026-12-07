use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::settings;
use crate::views;

#[derive(IntoElement)]
pub struct DownloadChoice {
    pub selected: settings::DownloadMode,
    pub on_select: views::DownloadModeHandler,
}

#[atomic_delegates]
impl RenderOnce for DownloadChoice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::{App, IntoElement as _, Window};
    use lele_preview_core::scene::Kind;

    use crate::settings;
    use crate::testing;
    use crate::testing::PreviewElement;
    use crate::views;
    use crate::views::DownloadChoice;

    #[test]
    fn download_choice_ui_png_preview() {
        let config = testing::preview_config(960, 540);
        let on_select: views::DownloadModeHandler =
            Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {});
        let elements: Vec<PreviewElement> = [
            settings::DownloadMode::AsIPlay,
            settings::DownloadMode::DecksNow,
            settings::DownloadMode::Never,
        ]
        .into_iter()
        .map(|selected| {
            let on_select = on_select.clone();
            PreviewElement {
                label: format!("{selected:?}"),
                build: Box::new(move |_cx: &mut App| {
                    let choice = match selected {
                        settings::DownloadMode::AsIPlay => DownloadChoice {
                            selected: settings::DownloadMode::AsIPlay,
                            on_select: on_select.clone(),
                        },
                        settings::DownloadMode::DecksNow => DownloadChoice {
                            selected: settings::DownloadMode::DecksNow,
                            on_select: on_select.clone(),
                        },
                        settings::DownloadMode::Never => DownloadChoice {
                            selected: settings::DownloadMode::Never,
                            on_select: on_select.clone(),
                        },
                    };
                    choice.into_any_element()
                }),
            }
        })
        .collect();
        let scene = testing::preview_scene("download_choice", Kind::Component, elements);
        scene.run(&config).expect("download choice PNG previews");
    }

    #[test]
    fn test_usage() {
        let choice = DownloadChoice {
            selected: settings::DownloadMode::AsIPlay,
            on_select: Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {}),
        };
        assert_eq!(choice.selected, settings::DownloadMode::AsIPlay);
    }
}
