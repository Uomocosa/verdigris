use gpui::{BoxShadow, px, rgba};

use crate::views;

pub fn button_shadows(scale: f32, pressed: bool) -> Vec<BoxShadow> {
    let (offset_y, blur) = if pressed { (2.0, 6.0) } else { (5.0, 14.0) };
    vec![
        BoxShadow::new(
            px(0.0),
            px(offset_y * scale),
            rgba(views::BUTTON_SHADOW).into(),
        )
        .blur_radius(px(blur * scale)),
        BoxShadow::new(px(0.0), px(1.5 * scale), rgba(0xffff_ff88).into()).inset(),
        BoxShadow::new(px(0.0), px(-3.0 * scale), rgba(0x0000_0044).into()).inset(),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::button_shadows;

    #[test]
    fn test_usage() {
        let resting = button_shadows(1.0, false);
        assert_eq!(resting.len(), 3);
        assert_eq!(resting[0].offset.y, px(5.0));
        assert_eq!(button_shadows(1.0, true)[0].offset.y, px(2.0));
        assert_eq!(button_shadows(2.0, false)[0].offset.y, px(10.0));
    }
}
