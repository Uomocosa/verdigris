use gpui::{BoxShadow, px, rgba};

use crate::views;

pub fn quiet_shadows(scale: f32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.0), px(2.0 * scale), rgba(views::CARD_SHADOW).into())
            .blur_radius(px(6.0 * scale)),
        BoxShadow::new(px(0.0), px(1.5 * scale), rgba(0xffff_ff45).into()).inset(),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::quiet_shadows;

    #[test]
    fn test_usage() {
        let shadows = quiet_shadows(1.0);
        assert_eq!(shadows.len(), 2);
        assert_eq!(shadows[0].offset.y, px(2.0));
        assert_eq!(quiet_shadows(2.0)[0].offset.y, px(4.0));
    }
}
