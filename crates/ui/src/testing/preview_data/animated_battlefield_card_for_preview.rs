use verdigris_rule_engine::testing::GRIZZLY_BEARS;

use crate::cards;
use crate::layout;
use crate::testing;

#[must_use]
pub fn animated_battlefield_card_for_preview() -> cards::BattlefieldCard {
    let definition = (GRIZZLY_BEARS.definition)();
    let card = if testing::PreviewCardTap::is_tapped() {
        testing::PreviewCard::new(definition).tapped().build()
    } else {
        testing::PreviewCard::new(definition).build()
    };
    cards::BattlefieldCard {
        card,
        width: layout::PREFERRED_FIELD_TILE_WIDTH,
        height: layout::PREFERRED_FIELD_TILE_HEIGHT,
        on_click: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use crate::testing::animated_battlefield_card_for_preview;

    #[test]
    fn test_usage() {
        testing::PreviewCardTap::set(false);
        assert!(!animated_battlefield_card_for_preview().card.is_tapped());
        testing::PreviewCardTap::set(true);
        assert!(animated_battlefield_card_for_preview().card.is_tapped());
    }
}
