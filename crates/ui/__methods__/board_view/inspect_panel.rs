use gpui::{AnyElement, IntoElement};

use crate::CardSnapshot;
use crate::views::{CardFace, CardView};

pub fn inspect_panel(card: &CardSnapshot) -> AnyElement {
    CardView {
        card: card.clone(),
        face: CardFace::Inspect,
        on_click: None,
    }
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
        assert_eq!(card.name, "Grizzly Bears");
    }
}
