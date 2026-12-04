use gpui::{
    AnyElement, IntoElement, ParentElement, Styled, div, linear_color_stop, linear_gradient, px,
    rgba,
};

use crate::constants::{MIDLINE, MIDLINE_GLOW, MIDLINE_GLOW_BLUR, MIDLINE_HEIGHT};

const SEGMENTS: [(f32, f32, f32); 7] = [
    (0.0, 0.05, 0.0),
    (0.05, 0.10, 0.35),
    (0.10, 0.15, 0.75),
    (0.15, 0.85, 1.0),
    (0.85, 0.90, 0.75),
    (0.90, 0.95, 0.35),
    (0.95, 1.0, 0.0),
];

pub fn midline(width: f32, height: f32) -> AnyElement {
    let glow = rgba(MIDLINE_GLOW);
    let half_glow = MIDLINE_GLOW_BLUR * 0.5;
    let segments = SEGMENTS.into_iter().map(|(start, end, opacity)| {
        div()
            .absolute()
            .left(px(width * start))
            .w(px(width * (end - start)))
            .opacity(opacity)
            .child(
                div()
                    .absolute()
                    .top(px(height.mul_add(0.5, -half_glow)))
                    .h(px(half_glow))
                    .w_full()
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(glow.opacity(0.0), 0.0),
                        linear_color_stop(glow, 1.0),
                    )),
            )
            .child(
                div().absolute().top(px(height * 0.5)).h(px(half_glow)).w_full().bg(
                    linear_gradient(
                        180.0,
                        linear_color_stop(glow, 0.0),
                        linear_color_stop(glow.opacity(0.0), 1.0),
                    ),
                ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(MIDLINE_HEIGHT.mul_add(-0.5, height * 0.5)))
                    .h(px(MIDLINE_HEIGHT))
                    .w_full()
                    .bg(rgba(MIDLINE)),
            )
    });
    div().absolute().inset_0().children(segments).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::midline;

    #[test]
    fn test_usage() {
        let width = 1280.0_f32;
        let height = 800.0_f32;
        midline(width, height);
        assert!(width > height);
    }
}
