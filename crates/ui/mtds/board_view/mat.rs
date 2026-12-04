use gpui::{
    AnyElement, BoxShadow, IntoElement, ParentElement, Styled, div, px, rgb, rgba,
    transparent_black,
};

use crate::constants::{MAT_CENTER, MAT_EDGE, MAT_HIGHLIGHT, VIGNETTE_OPACITY, VIGNETTE_WIDTH};

const HIGHLIGHT_CORE: f32 = 12.0;
const HIGHLIGHT_SPREAD: f32 = 120.0;
const HIGHLIGHT_BLUR: f32 = 280.0;
const HIGHLIGHT_POSITIONS: [(f32, f32); 3] = [(0.22, 0.18), (0.74, 0.30), (0.50, 0.78)];

pub fn mat(width: f32, height: f32) -> AnyElement {
    let short_side = width.min(height);
    let vignette = BoxShadow::new(
        px(0.0),
        px(0.0),
        rgb(MAT_EDGE).opacity(VIGNETTE_OPACITY).into(),
    )
    .blur_radius(px(short_side * VIGNETTE_WIDTH));
    let near_edge = BoxShadow::new(
        px(0.0),
        px(0.0),
        rgb(MAT_EDGE).opacity(VIGNETTE_OPACITY).into(),
    )
    .blur_radius(px(short_side * VIGNETTE_WIDTH * 0.5))
    .inset();
    let highlights = HIGHLIGHT_POSITIONS.into_iter().map(|(x, y)| {
        div()
            .absolute()
            .left(px(width.mul_add(x, -HIGHLIGHT_CORE * 0.5)))
            .top(px(height.mul_add(y, -HIGHLIGHT_CORE * 0.5)))
            .w(px(HIGHLIGHT_CORE))
            .h(px(HIGHLIGHT_CORE))
            .bg(transparent_black())
            .shadow(vec![
                BoxShadow::new(px(0.0), px(0.0), rgba(MAT_HIGHLIGHT).into())
                    .spread_radius(px(HIGHLIGHT_SPREAD))
                    .blur_radius(px(HIGHLIGHT_BLUR)),
            ])
            .into_any_element()
    });
    div()
        .absolute()
        .inset_0()
        .bg(rgb(MAT_CENTER))
        .children(highlights)
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(transparent_black())
                .shadow(vec![vignette.inset(), near_edge]),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::mat;

    #[test]
    fn test_usage() {
        let width = 1280.0_f32;
        let height = 800.0_f32;
        mat(width, height);
        assert!(width > height);
    }
}
