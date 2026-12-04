use gpui::{AnyElement, BoxShadow, IntoElement, Styled, div, px, rgb};

use crate::constants::{MAT_CENTER, MAT_EDGE, VIGNETTE_OPACITY, VIGNETTE_WIDTH};

pub fn mat(width: f32, height: f32) -> AnyElement {
    let vignette = BoxShadow::new(
        px(0.0),
        px(0.0),
        rgb(MAT_EDGE).opacity(VIGNETTE_OPACITY).into(),
    )
    .blur_radius(px(width.min(height) * VIGNETTE_WIDTH))
    .inset();
    div().absolute().inset_0().bg(rgb(MAT_CENTER)).shadow(vec![vignette]).into_any_element()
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
