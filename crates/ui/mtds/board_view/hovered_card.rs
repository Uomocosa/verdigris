use crate::CardVisibility;
use crate::{BoardView, CardSnapshot};

pub fn hovered_card(view: &BoardView) -> Option<CardSnapshot> {
    let hovered = view.hovered?;
    view.snapshot
        .players
        .iter()
        .flat_map(|player| {
            player.hand.iter().chain(player.battlefield.iter()).chain(player.graveyard.iter())
        })
        .find(|card| card.entity == hovered)
        .filter(|card| card.visibility == CardVisibility::Front)
        .cloned()
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::hovered_card;
    use crate::BoardView;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        assert_eq!(hovered_card(&view), None);
    }

    #[test]
    fn hovering_a_hand_card_returns_the_front_visible_snapshot() {
        use crate::testing;

        let view = BoardView::from(EngineHost::new_two_player());
        let card = view
            .snapshot
            .players
            .first()
            .and_then(|player| player.hand.first())
            .expect("a card in the opening hand")
            .clone();
        let view = BoardView {
            hovered: Some(card.entity),
            ..testing::board_view_for_preview(testing::PreviewBoardState::Opening)
        };
        assert_eq!(hovered_card(&view), Some(card));
    }
}
