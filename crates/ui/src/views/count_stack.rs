use atomic_delegate_macros::atomic_delegates;
use std::sync::Arc;

use gpui::{
    AnyElement, App, IntoElement, ObjectFit, RenderImage, RenderOnce, Styled, StyledImage as _,
    Window, div, img, px, rgb,
};

use crate::CardSnapshot;
use crate::cards;
use crate::views;

#[derive(Clone, IntoElement)]
pub struct CountStack {
    pub label: String,
    pub count: usize,
    pub top: Option<CardSnapshot>,
    pub card_height: f32,
    pub on_hover: Option<views::HoverResolver>,
    pub hidden_top: bool,
}

#[atomic_delegates]
impl RenderOnce for CountStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl CountStack {
    pub(crate) fn count_badge(&self) -> AnyElement {}

    pub(crate) fn top_card_pile(
        &self,
        card: &CardSnapshot,
        card_width: f32,
        corner_radius: f32,
        pad: f32,
        underlayers: usize,
        scale_factor: f32,
    ) -> AnyElement {
    }

    #[must_use]
    pub(crate) fn back_image(width_px: u32, height_px: u32) -> Option<Arc<RenderImage>> {}
}

impl CountStack {
    pub(crate) fn back_layer(
        corner_radius: f32,
        width: f32,
        height: f32,
        scale_factor: f32,
    ) -> AnyElement {
        let width_px = cards::TiltedImage::whole_number(width * scale_factor);
        let height_px = cards::TiltedImage::whole_number(height * scale_factor);
        Self::back_image(width_px, height_px).map_or_else(
            || {
                div()
                    .size_full()
                    .rounded(px(corner_radius))
                    .bg(rgb(views::CARD_BACK_TINT))
                    .into_any_element()
            },
            |image| {
                img(image)
                    .object_fit(ObjectFit::Cover)
                    .size_full()
                    .rounded(px(corner_radius))
                    .into_any_element()
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::layout::HAND_CARD_HEIGHT_DESIGN as HAND_CARD_HEIGHT;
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
                    card_height: HAND_CARD_HEIGHT,
                    on_hover: None,
                    hidden_top: false,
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
                    card_height: HAND_CARD_HEIGHT,
                    on_hover: None,
                    hidden_top: false,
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
            card_height: HAND_CARD_HEIGHT,
            on_hover: None,
            hidden_top: false,
        };
        assert_eq!(stack.label, "Library");
        assert_eq!(stack.count, 20);
        assert!(stack.top.is_none());
    }
}
