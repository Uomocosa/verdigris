use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::views;

#[derive(IntoElement)]
pub struct ActionBar {
    pub can_attack: bool,
    pub on_pass: Option<views::ClickHandler>,
    pub on_next: Option<views::ClickHandler>,
    pub on_attack: Option<views::ClickHandler>,
    pub on_new_game: Option<views::ClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for ActionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::testing;
    use crate::testing::{ActionBarPreviewState, PreviewElement};

    use super::ActionBar;

    #[test]
    fn action_bar_ui_png_preview() {
        let config = testing::preview_config(960, 540);
        let elements = [
            (ActionBarPreviewState::Enabled, "all enabled"),
            (ActionBarPreviewState::Disabled, "all disabled"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |_cx: &mut App| {
                testing::action_bar_for_preview(state).into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("action_bar", Kind::Component, elements);
        scene.run(&config).expect("action bar PNG previews");
    }

    #[test]
    fn test_usage() {
        let bar = ActionBar {
            can_attack: false,
            on_pass: None,
            on_next: None,
            on_attack: None,
            on_new_game: None,
        };
        assert!(!bar.can_attack);
        assert!(bar.on_pass.is_none());
        assert!(bar.on_next.is_none());
        assert!(bar.on_attack.is_none());
        assert!(bar.on_new_game.is_none());
    }
}
