use verdigris_rule_engine::testing::GRIZZLY_BEARS;

use crate::testing;
use crate::views;

#[must_use]
pub fn animated_card_view_for_preview() -> views::CardView {
    let definition = (GRIZZLY_BEARS.definition)();
    let card = if testing::PreviewCardTap::is_tapped() {
        testing::PreviewCard::new(definition).tapped().build()
    } else {
        testing::PreviewCard::new(definition).build()
    };
    testing::card_view_for_preview(card, views::CardFace::Full, false)
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use crate::testing::animated_card_view_for_preview;

    #[test]
    fn test_usage() {
        testing::PreviewCardTap::set(false);
        assert!(!animated_card_view_for_preview().card.is_tapped());
        testing::PreviewCardTap::set(true);
        assert!(animated_card_view_for_preview().card.is_tapped());
    }
}
