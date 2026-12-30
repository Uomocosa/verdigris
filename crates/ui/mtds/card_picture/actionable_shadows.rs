use gpui::{BoxShadow, px, rgba};

use crate::CardSnapshot;
use crate::views::{ACTIONABLE_GLOW, CARD_GLOW_BLUR, CARD_GLOW_SPREAD, CARD_SHADOW};

pub fn actionable_shadows(card: &CardSnapshot) -> Vec<BoxShadow> {
    let mut shadows =
        vec![BoxShadow::new(px(0.0), px(6.0), rgba(CARD_SHADOW).into()).blur_radius(px(14.0))];
    if card.is_playable() {
        shadows.push(
            BoxShadow::new(px(0.0), px(0.0), rgba(ACTIONABLE_GLOW).into())
                .blur_radius(px(CARD_GLOW_BLUR))
                .spread_radius(px(CARD_GLOW_SPREAD)),
        );
    }
    shadows
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::testing::PreviewCard;

    use super::actionable_shadows;

    #[test]
    fn test_usage() {
        let definition = (GRIZZLY_BEARS.definition)();
        let plain = PreviewCard::new(definition.clone()).build();
        let playable = PreviewCard::new(definition).playable().build();
        assert_eq!(actionable_shadows(&plain).len(), 1);
        assert_eq!(actionable_shadows(&playable).len(), 2);
    }
}
