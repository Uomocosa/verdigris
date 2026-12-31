use crate::CardView;
use crate::cards;

#[must_use]
pub fn battlefield_card_for_preview(
    card: &CardView,
    width: f32,
    height: f32,
) -> cards::BattlefieldCard {
    cards::BattlefieldCard {
        card: card.clone(),
        width,
        height,
        on_click: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;
    use crate::testing::CardPreviewState;

    use super::battlefield_card_for_preview;

    #[test]
    fn test_usage() {
        let card = testing::card_view_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let view = battlefield_card_for_preview(
            &card,
            layout::FIELD_CARD_WIDTH,
            layout::PREFERRED_FIELD_TILE_HEIGHT,
        );
        assert_eq!(view.card.name(), "Grizzly Bears");
        assert_eq!(view.width, layout::FIELD_CARD_WIDTH);
    }
}
