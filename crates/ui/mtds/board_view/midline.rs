use gpui::{
    AnyElement, IntoElement, ParentElement, Styled, div, linear_color_stop, linear_gradient, px,
    rgba,
};

use crate::constants::{MIDLINE, MIDLINE_GLOW, MIDLINE_GLOW_BLUR, MIDLINE_HEIGHT};

const FADE_FRACTION: f32 = 0.15;
const FADE_STRIPS: usize = 24;

pub fn midline(width: f32, height: f32) -> AnyElement {
    let glow = rgba(MIDLINE_GLOW);
    let core = rgba(MIDLINE);
    let half_glow = MIDLINE_GLOW_BLUR * 0.5;
    let fade_width = width * FADE_FRACTION;
    let as_f32 = |value: usize| f32::from(u16::try_from(value).unwrap_or(u16::MAX));
    let strip_width = fade_width / as_f32(FADE_STRIPS);
    let glow_halves = || {
        (
            div()
                .absolute()
                .top(px(height.mul_add(0.5, -half_glow)))
                .h(px(half_glow))
                .w_full()
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(glow.opacity(0.0), 0.0),
                    linear_color_stop(glow, 1.0),
                ))
                .into_any_element(),
            div()
                .absolute()
                .top(px(height * 0.5))
                .h(px(half_glow))
                .w_full()
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(glow, 0.0),
                    linear_color_stop(glow.opacity(0.0), 1.0),
                ))
                .into_any_element(),
        )
    };
    let glow_strip = |start: f32, end: f32, opacity: f32| {
        let (top, bottom) = glow_halves();
        div()
            .absolute()
            .left(px(start))
            .w(px(end - start))
            .opacity(opacity)
            .child(top)
            .child(bottom)
            .into_any_element()
    };
    let mut segments = Vec::new();
    for index in 0..FADE_STRIPS {
        let start = as_f32(index) * strip_width;
        segments.push(glow_strip(
            start,
            start + strip_width,
            strip_width.mul_add(0.5, start) / fade_width,
        ));
    }
    segments.push(glow_strip(fade_width, width - fade_width, 1.0));
    for index in 0..FADE_STRIPS {
        let offset = as_f32(index) * strip_width;
        let start = width - fade_width + offset;
        segments.push(glow_strip(
            start,
            start + strip_width,
            1.0 - strip_width.mul_add(0.5, offset) / fade_width,
        ));
    }
    let core_band = div()
        .absolute()
        .left(px(0.0))
        .top(px(height.mul_add(0.5, MIDLINE_HEIGHT * -0.5)))
        .w(px(width))
        .h(px(MIDLINE_HEIGHT))
        .child(
            div().absolute().left(px(0.0)).w(px(fade_width)).h(px(MIDLINE_HEIGHT)).bg(
                linear_gradient(
                    90.0,
                    linear_color_stop(core.opacity(0.0), 0.0),
                    linear_color_stop(core, 1.0),
                ),
            ),
        )
        .child(
            div()
                .absolute()
                .left(px(fade_width))
                .w(px(fade_width.mul_add(-2.0, width)))
                .h(px(MIDLINE_HEIGHT))
                .bg(core),
        )
        .child(
            div()
                .absolute()
                .left(px(width - fade_width))
                .w(px(fade_width))
                .h(px(MIDLINE_HEIGHT))
                .bg(linear_gradient(
                    90.0,
                    linear_color_stop(core, 0.0),
                    linear_color_stop(core.opacity(0.0), 1.0),
                )),
        );
    div().absolute().inset_0().children(segments).child(core_band).into_any_element()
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
