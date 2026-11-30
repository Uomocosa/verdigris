use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;

#[derive(IntoElement)]
pub struct CountStack {
    pub label: String,
    pub count: usize,
    pub top: Option<CardSnapshot>,
}

#[atomic_delegates]
impl RenderOnce for CountStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl CountStack {
    pub(crate) fn count_badge(&self) -> AnyElement {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::testing;
    use crate::testing::PreviewElement;

    use super::CountStack;

    #[test]
    fn count_stack_ui_png_preview() {
        let config = testing::preview_config(480, 300);
        let library = PreviewElement {
            label: "Library 20".to_owned(),
            build: Box::new(|_cx: &mut App| {
                CountStack {
                    label: "Library".to_owned(),
                    count: 20,
                    top: None,
                }
                .into_any_element()
            }),
        };
        let graveyard = PreviewElement {
            label: "Graveyard with top card".to_owned(),
            build: Box::new(|_cx: &mut App| {
                let top = testing::card_snapshot_for_preview(
                    testing::CardPreviewState::UntappedGrizzlyBears,
                );
                CountStack {
                    label: "Graveyard".to_owned(),
                    count: 3,
                    top: Some(top),
                }
                .into_any_element()
            }),
        };
        let empty = PreviewElement {
            label: "Empty graveyard".to_owned(),
            build: Box::new(|_cx: &mut App| {
                testing::count_stack_for_preview("Graveyard", 0).into_any_element()
            }),
        };
        let scene = testing::preview_scene(
            "count_stack",
            Kind::Component,
            vec![library, graveyard, empty],
        );
        scene.run(&config).expect("count stack PNG previews");
    }

    #[test]
    fn test_usage() {
        let stack = CountStack {
            label: "Library".to_owned(),
            count: 20,
            top: None,
        };
        assert_eq!(stack.label, "Library");
        assert_eq!(stack.count, 20);
        assert!(stack.top.is_none());
    }
}
