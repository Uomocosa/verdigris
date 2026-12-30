use gpui::{BoxShadow, px, rgb, rgba};

use crate::cards;
use crate::views::{BUTTON_SHADOW, PRIORITY_GLOW, PRIORITY_RING};

pub fn avatar_shadows(has_priority: bool, scale: f32, strength: f32) -> Vec<BoxShadow> {
    let mut shadows = Vec::new();
    if has_priority {
        shadows.push(
            BoxShadow::new(px(0.0), px(0.0), rgb(PRIORITY_RING).into())
                .spread_radius(px(2.0 * scale)),
        );
        let glow_alpha = u8::try_from(cards::TiltedImage::whole_number(
            144.0 * strength.clamp(0.0, 1.0),
        ))
        .unwrap_or(u8::MAX);
        let glow = (PRIORITY_GLOW & 0xffff_ff00) | u32::from(glow_alpha);
        shadows.push(
            BoxShadow::new(px(0.0), px(0.0), rgba(glow).into())
                .blur_radius(px(26.0 * scale))
                .spread_radius(px(8.0 * scale)),
        );
    }
    shadows.push(
        BoxShadow::new(px(0.0), px(4.0 * scale), rgba(BUTTON_SHADOW).into())
            .blur_radius(px(12.0 * scale)),
    );
    shadows
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::avatar_shadows;

    #[test]
    fn test_usage() {
        let glowing = avatar_shadows(true, 1.0, 1.0);
        assert_eq!(glowing.len(), 3);
        assert_eq!(glowing[0].spread_radius, px(2.0));
        assert_eq!(glowing[0].color, gpui::rgb(0x00ff_e2a0).into());
        assert_eq!(glowing[1].blur_radius, px(26.0));
        assert_eq!(glowing[1].spread_radius, px(8.0));
        assert_eq!(glowing[1].color, gpui::rgba(0xffc8_5a90).into());
        assert_eq!(avatar_shadows(false, 1.0, 1.0).len(), 1);
        assert_eq!(avatar_shadows(true, 2.0, 1.0)[1].blur_radius, px(52.0));
        let dimmed = avatar_shadows(true, 1.0, 0.7);
        assert_eq!(dimmed[1].color, gpui::rgba(0xffc8_5a65).into());
    }
}
