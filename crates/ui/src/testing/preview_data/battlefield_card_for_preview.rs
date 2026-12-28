use crate::CardSnapshot;
use crate::cards;

#[must_use]
pub fn battlefield_card_for_preview(
    card: &CardSnapshot,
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
        let card = testing::card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let view = battlefield_card_for_preview(
            &card,
            layout::PREFERRED_FIELD_TILE_WIDTH,
            layout::PREFERRED_FIELD_TILE_HEIGHT,
        );
        assert_eq!(view.card.name(), "Grizzly Bears");
        assert_eq!(view.width, layout::PREFERRED_FIELD_TILE_WIDTH);
    }
}
