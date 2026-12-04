use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgba};

use crate::CardSnapshot;
use crate::views::{CardFace, CardView, SELECTED_GLOW};

pub fn inspect_panel(card: &CardSnapshot) -> AnyElement {
    div()
        .rounded(px(12.0))
        .border_2()
        .border_color(rgba(SELECTED_GLOW))
        .child(CardView {
            card: card.clone(),
            face: CardFace::Inspect,
            on_click: None,
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use crate::testing::CardPreviewState;

    use super::inspect_panel;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        inspect_panel(&card);
        assert_eq!(card.name(), "Grizzly Bears");
    }
}
