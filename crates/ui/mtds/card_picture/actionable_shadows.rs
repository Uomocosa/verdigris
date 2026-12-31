use gpui::{BoxShadow, px, rgba};

use crate::CardView;
use crate::views::{
    CARD_GLOW_BLUR, CARD_GLOW_SPREAD, CARD_SHADOW_FAR, CARD_SHADOW_NEAR, PLAYABLE_GLOW,
    SELECTED_GLOW,
};

pub fn actionable_shadows(card: &CardView, width: f32) -> Vec<BoxShadow> {
    let unit = width / 140.0;
    let mut shadows = vec![
        BoxShadow::new(px(0.0), px(unit), rgba(CARD_SHADOW_NEAR).into())
            .blur_radius(px(2.0 * unit)),
        BoxShadow::new(px(0.0), px(7.0 * unit), rgba(CARD_SHADOW_FAR).into())
            .blur_radius(px(14.0 * unit)),
    ];
    if card.is_selected() {
        shadows.push(
            BoxShadow::new(px(0.0), px(0.0), rgba(SELECTED_GLOW).into())
                .blur_radius(px(CARD_GLOW_BLUR * unit))
                .spread_radius(px(CARD_GLOW_SPREAD * unit)),
        );
    } else if card.is_playable() {
        shadows.push(
            BoxShadow::new(px(0.0), px(0.0), rgba(PLAYABLE_GLOW).into())
                .blur_radius(px(CARD_GLOW_BLUR * unit))
                .spread_radius(px(CARD_GLOW_SPREAD * unit)),
        );
    }
    shadows
}

#[cfg(test)]
mod tests {
    use gpui::px;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::testing::PreviewCard;
    use crate::views::{CARD_SHADOW_FAR, CARD_SHADOW_NEAR, PLAYABLE_GLOW};

    use super::actionable_shadows;

    #[test]
    fn test_usage() {
        let definition = (GRIZZLY_BEARS.definition)();
        let plain = PreviewCard::new(definition.clone()).build();
        let playable = PreviewCard::new(definition).playable().build();
        let plain_shadows = actionable_shadows(&plain, 140.0);
        assert_eq!(plain_shadows.len(), 2);
        assert_eq!(plain_shadows[0].offset.y, px(1.0));
        assert_eq!(plain_shadows[0].blur_radius, px(2.0));
        assert_eq!(plain_shadows[0].color, gpui::rgba(CARD_SHADOW_NEAR).into());
        assert_eq!(plain_shadows[1].offset.y, px(7.0));
        assert_eq!(plain_shadows[1].blur_radius, px(14.0));
        assert_eq!(plain_shadows[1].color, gpui::rgba(CARD_SHADOW_FAR).into());
        assert_eq!(actionable_shadows(&plain, 70.0)[0].offset.y, px(0.5));
        let glowing = actionable_shadows(&playable, 140.0);
        assert_eq!(glowing.len(), 3);
        assert_eq!(glowing[2].color, gpui::rgba(PLAYABLE_GLOW).into());
        assert_eq!(glowing[2].blur_radius, px(16.0));
        assert_eq!(glowing[2].spread_radius, px(4.0));
    }
}
