use crate::CardSnapshot;
use crate::views;

#[must_use]
pub fn card_view_for_preview(card: CardSnapshot, is_clickable: bool) -> views::CardView {
    let on_click: Option<views::ClickHandler> = if is_clickable {
        Some(Box::new(
            |_: &gpui::ClickEvent, _: &mut gpui::Window, _: &mut gpui::App| {},
        ))
    } else {
        None
    };
    views::CardView { card, on_click }
}

#[cfg(test)]
mod tests {
    use crate::testing::CardPreviewState;
    use crate::testing::card_snapshot_for_preview;
    use crate::testing::card_view_for_preview;

    #[test]
    fn test_usage() {
        let card = card_snapshot_for_preview(CardPreviewState::UntappedForest);
        let view = card_view_for_preview(card, true);
        assert_eq!(view.card.name, "Forest");
        assert!(view.on_click.is_some());
    }
}
