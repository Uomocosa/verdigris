use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::settings;
use crate::views;

#[derive(IntoElement)]
pub struct FirstRunDialog {
    pub selected: settings::DownloadMode,
    pub on_select: views::DownloadModeHandler,
    pub on_continue: views::DownloadModeHandler,
}

#[atomic_delegates]
impl RenderOnce for FirstRunDialog {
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
    use crate::views::FirstRunDialog;

    #[test]
    fn first_run_ui_png_preview() {
        let config = testing::preview_config(960, 540);
        let on_select: views::DownloadModeHandler =
            Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {});
        let on_continue: views::DownloadModeHandler =
            Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {});
        let elements: Vec<PreviewElement> = [
            settings::DownloadMode::AsIPlay,
            settings::DownloadMode::DecksNow,
        ]
        .into_iter()
        .map(|selected| {
            let on_select = on_select.clone();
            let on_continue = on_continue.clone();
            PreviewElement {
                label: format!("{selected:?}"),
                build: Box::new(move |_cx: &mut App| {
                    let dialog = match selected {
                        settings::DownloadMode::AsIPlay => FirstRunDialog {
                            selected: settings::DownloadMode::AsIPlay,
                            on_select: on_select.clone(),
                            on_continue: on_continue.clone(),
                        },
                        settings::DownloadMode::DecksNow => FirstRunDialog {
                            selected: settings::DownloadMode::DecksNow,
                            on_select: on_select.clone(),
                            on_continue: on_continue.clone(),
                        },
                        settings::DownloadMode::Never => FirstRunDialog {
                            selected: settings::DownloadMode::Never,
                            on_select: on_select.clone(),
                            on_continue: on_continue.clone(),
                        },
                    };
                    dialog.into_any_element()
                }),
            }
        })
        .collect();
        let scene = testing::preview_scene("first_run", Kind::Component, elements);
        scene.run(&config).expect("first-run dialog PNG previews");
    }

    #[test]
    fn test_usage() {
        let dialog = FirstRunDialog {
            selected: settings::DownloadMode::AsIPlay,
            on_select: Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {}),
            on_continue: Rc::new(|_: &settings::DownloadMode, _: &mut Window, _: &mut App| {}),
        };
        assert_eq!(dialog.selected, settings::DownloadMode::AsIPlay);
    }
}
