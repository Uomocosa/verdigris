use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::layout;
use crate::views;

#[derive(IntoElement)]
pub struct ActionBar {
    pub can_attack: bool,
    pub has_priority: bool,
    pub on_pass: Option<views::ClickHandler>,
    pub on_next: Option<views::ClickHandler>,
    pub on_attack: Option<views::ClickHandler>,
    pub scale: f32,
}

#[atomic_delegates]
impl RenderOnce for ActionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

impl ActionBar {
    pub(crate) fn primary_action(&self) -> (&'static str, Option<views::ClickHandler>) {
        if self.can_attack && self.on_attack.is_some() {
            ("Attack", self.on_attack.clone())
        } else if self.on_pass.is_some() {
            ("Pass", self.on_pass.clone())
        } else {
            ("Pass", None)
        }
    }
}

#[atomic_delegates]
impl ActionBar {
    pub(crate) fn quiet_button(
        label: &'static str,
        handler: Option<views::ClickHandler>,
        rect: layout::Rect,
        scale: f32,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn primary_button(
        label: &'static str,
        handler: Option<views::ClickHandler>,
        has_priority: bool,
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
                        has_priority: true,
                        on_pass: click_handler(),
                        on_next: click_handler(),
                        on_attack: click_handler(),
                        scale: 1.0,
                    },
                    ActionBarPreviewState::Disabled => ActionBar {
                        can_attack: false,
                        has_priority: false,
                        on_pass: None,
                        on_next: None,
                        on_attack: None,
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
            has_priority: false,
            on_pass: None,
            on_next: None,
            on_attack: None,
            scale: 1.0,
        };
        assert!(!bar.can_attack);
        assert!(bar.on_pass.is_none());
        assert!(bar.on_next.is_none());
        assert!(bar.on_attack.is_none());
        assert_eq!(bar.scale, 1.0);
    }
}
