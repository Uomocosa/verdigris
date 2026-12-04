use gpui::{AnyElement, BoxShadow, IntoElement, Styled, div, px, rgba};

use crate::constants::{MIDLINE, MIDLINE_GLOW, MIDLINE_GLOW_BLUR, MIDLINE_HEIGHT};

pub fn midline(height: f32) -> AnyElement {
    div()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .top(px(height * 0.5))
        .h(px(MIDLINE_HEIGHT))
        .bg(rgba(MIDLINE))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(0.0), rgba(MIDLINE_GLOW).into())
                .blur_radius(px(MIDLINE_GLOW_BLUR)),
        ])
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::midline;

    #[test]
    fn test_usage() {
        let height = 800.0_f32;
        midline(height);
        assert!(height > 0.0);
    }
}
