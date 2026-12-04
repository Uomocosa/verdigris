use gpui::{BoxShadow, px, rgba};

use crate::views::{
    ACTIONABLE_GLOW, CARD_GLOW_BLUR, CARD_GLOW_SPREAD, CARD_SHADOW, CardFace, CardView,
};

pub fn actionable_shadows(view: &CardView) -> Vec<BoxShadow> {
    let mut shadows =
        vec![BoxShadow::new(px(0.0), px(6.0), rgba(CARD_SHADOW).into()).blur_radius(px(14.0))];
    if view.card.playable && !matches!(view.face, CardFace::Back) {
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
    use crate::testing;
    use crate::views::{CardFace, CardView};

    use super::actionable_shadows;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let mut view = CardView {
            card,
            face: CardFace::Full,
            on_click: None,
        };
        view.card.playable = false;
        assert_eq!(actionable_shadows(&view).len(), 1);
        view.card.playable = true;
        assert_eq!(actionable_shadows(&view).len(), 2);
        view.card.playable = true;
        view.face = CardFace::Back;
        assert_eq!(actionable_shadows(&view).len(), 1);
    }
}
