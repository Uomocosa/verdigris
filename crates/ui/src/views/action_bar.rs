use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::layout;
use crate::views;

#[derive(IntoElement)]
pub struct ActionBar {
    pub can_attack: bool,
    pub primary_label: String,
    pub primary_enabled: bool,
    pub on_pass: Option<views::ClickHandler>,
    pub on_next: Option<views::ClickHandler>,
    pub on_attack: Option<views::ClickHandler>,
    pub on_confirm: Option<views::ClickHandler>,
    pub scale: f32,
}

#[atomic_delegates]
impl RenderOnce for ActionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[rustfmt::skip]
impl ActionBar {
    pub(crate) fn clickable(handler: Option<&views::ClickHandler>) -> bool {
        handler.is_some()
    }
}

impl ActionBar {
    pub(crate) const fn opacity_of(enabled: bool) -> f32 {
        if enabled {
            1.0
        } else {
            views::DISABLED_OPACITY
        }
    }

    pub(crate) fn primary_action(&self) -> (String, Option<views::ClickHandler>) {
        if self.primary_enabled {
            (
                self.primary_label.clone(),
                self.on_confirm.clone().or_else(|| self.on_pass.clone()),
            )
        } else {
            (self.primary_label.clone(), None)
        }
    }
}

#[atomic_delegates]
impl ActionBar {
    pub(crate) fn button_shadows(scale: f32, pressed: bool) -> Vec<gpui::BoxShadow> {}

    pub(crate) fn main_gradient(from: u32, to: u32) -> gpui::Background {}

    pub(crate) fn quiet_text_size(label: &str, box_width: f32, scale: f32) -> f32 {}

    pub(crate) fn quiet_lines(label: &str, box_width: f32, scale: f32) -> Vec<String> {}

    pub(crate) fn quiet_shadows(scale: f32) -> Vec<gpui::BoxShadow> {}

    pub(crate) fn quiet_button(
        label: &'static str,
        handler: Option<views::ClickHandler>,
        rect: layout::Rect,
        scale: f32,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn primary_button(
        label: String,
        handler: Option<views::ClickHandler>,
        rect: layout::Rect,
        scale: f32,
    ) -> gpui::AnyElement {
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::{App, ClickEvent, IntoElement as _, Window};
    use lele_preview_core::scene::Kind;

    use crate::testing;
    use crate::testing::{ActionBarPreviewState, PreviewElement};
    use crate::views::ClickHandler;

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
                let click_handler = || -> Option<ClickHandler> {
                    Some(Rc::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {}))
                };
                let bar = match state {
                    ActionBarPreviewState::Enabled => ActionBar {
                        can_attack: true,
                        primary_label: "Attack".to_owned(),
                        primary_enabled: true,
                        on_pass: click_handler(),
                        on_next: click_handler(),
                        on_attack: click_handler(),
                        on_confirm: click_handler(),
                        scale: 1.0,
                    },
                    ActionBarPreviewState::Disabled => ActionBar {
                        can_attack: false,
                        primary_label: "Pass".to_owned(),
                        primary_enabled: false,
                        on_pass: None,
                        on_next: None,
                        on_attack: None,
                        on_confirm: None,
                        scale: 1.0,
                    },
                };
                bar.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("action_bar", Kind::Component, elements);
        scene.run(&config).expect("action bar PNG previews");
    }

    #[test]
    fn test_usage() {
        let enabled = testing::action_bar_for_preview(testing::ActionBarPreviewState::Enabled);
        assert_eq!(enabled.primary_action().0, "Attack");
        assert!(enabled.primary_action().1.is_some());
        let bar = ActionBar {
            can_attack: false,
            primary_label: "Pass".to_owned(),
            primary_enabled: false,
            on_pass: None,
            on_next: None,
            on_attack: None,
            on_confirm: None,
            scale: 1.0,
        };
        assert!(!bar.can_attack);
        assert!(bar.on_pass.is_none());
        assert!(bar.on_next.is_none());
        assert!(bar.on_attack.is_none());
        assert_eq!(bar.scale, 1.0);
    }
}
