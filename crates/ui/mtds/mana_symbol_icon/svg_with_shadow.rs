use std::sync::Arc;

use gpui::{AnyElement, IntoElement, ParentElement, RenderImage, Styled, div, img, px, rgb};

use crate::cards;

pub fn svg_with_shadow(image: &Arc<RenderImage>, diameter: f32) -> AnyElement {
    div()
        .relative()
        .w(px(diameter))
        .h(px(diameter))
        .child(
            div()
                .absolute()
                .left(px(-diameter * 0.06))
                .top(px(diameter * 0.06))
                .w(px(diameter))
                .h(px(diameter))
                .rounded_full()
                .bg(rgb(cards::INK)),
        )
        .child(
            img(Arc::clone(image))
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(px(diameter))
                .h(px(diameter)),
        )
        .into_any_element()
}

// no test_usage necessary
