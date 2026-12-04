use std::rc::Rc;

use crate::CardSnapshot;
use crate::views;

#[must_use]
pub fn card_view_for_preview(
    card: CardSnapshot,
    face: views::CardFace,
    is_clickable: bool,
) -> views::CardView {
    let on_click: Option<views::ClickHandler> = if is_clickable {
        Some(Rc::new(
            |_: &gpui::ClickEvent, _: &mut gpui::Window, _: &mut gpui::App| {},
        ))
    } else {
        None
    };
    views::CardView {
        card,
        face,
        on_click,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::CardPreviewState;
    use crate::testing::card_snapshot_for_preview;
    use crate::testing::card_view_for_preview;
    use crate::views::CardFace;

    #[test]
    fn test_usage() {
        let card = card_snapshot_for_preview(CardPreviewState::UntappedForest);
        let view = card_view_for_preview(card, CardFace::Full, true);
        assert_eq!(view.card.name(), "Forest");
        assert_eq!(view.face, CardFace::Full);
        assert!(view.on_click.is_some());
    }
}
