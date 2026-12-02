use crate::testing;
use crate::views;

#[must_use]
pub fn animated_card_view_for_preview() -> views::CardView {
    let mut card =
        testing::card_snapshot_for_preview(testing::CardPreviewState::TappedGrizzlyBears);
    card.tapped = testing::PreviewCardTap::is_tapped();
    testing::card_view_for_preview(card, views::CardFace::Full, false)
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use crate::testing::animated_card_view_for_preview;

    #[test]
    fn test_usage() {
        testing::PreviewCardTap::set(false);
        assert!(!animated_card_view_for_preview().card.tapped);
        testing::PreviewCardTap::set(true);
        assert!(animated_card_view_for_preview().card.tapped);
    }
}
