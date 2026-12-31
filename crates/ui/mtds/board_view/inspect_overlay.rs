use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::layout;
use crate::{BoardView, CardView, View};

pub fn inspect_overlay(card: &CardView, layout: &layout::BoardLayout, board: &View) -> AnyElement {
    let Some(placement) = BoardView::inspect_placement(card, layout, board) else {
        return div().into_any_element();
    };
    div()
        .absolute()
        .left(px(placement.x))
        .top(px(placement.y))
        .child(BoardView::inspect_panel(card, layout))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::View;
    use crate::cards;
    use crate::constants;
    use crate::layout;
    use crate::testing;
    use crate::testing::CardPreviewState;
    use crate::{BoardView, EngineHost};

    use super::inspect_overlay;

    #[test]
    fn test_usage() {
        let card = testing::card_view_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        inspect_overlay(&card, &layout, &view.view);
        assert_eq!(card.name(), "Grizzly Bears");
    }

    #[test]
    fn portrait_overlay_sits_away_from_the_hovered_card_in_the_middle() {
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let own = board.players.first().expect("two players");
        let creature = own
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("own creature");
        inspect_overlay(creature, &layout, &board);
        let centre = BoardView::hovered_centre(&board, &layout, creature);
        assert!((centre.y - 123.2_f32.mul_add(0.5, 578.0)).abs() < 0.01);
        let placement =
            BoardView::inspect_placement(creature, &layout, &board).expect("a placement");
        assert_eq!(placement.width, constants::PORTRAIT_INSPECT_CARD_WIDTH);
        let panel_height = cards::HandCard::height_for(placement.width);
        assert_eq!(placement.height, panel_height);
        assert!((panel_height.mul_add(0.5, placement.y) - layout.midline_y()).abs() < 0.01);
        let hovered = BoardView::hovered_rect(&board, &layout, creature);
        assert!(
            !(placement.x < hovered.x + hovered.width
                && hovered.x < placement.x + placement.width
                && placement.y < hovered.y + hovered.height
                && hovered.y < placement.y + placement.height),
            "{placement:?} vs {hovered:?}"
        );
        assert_eq!(creature.name(), "Grizzly Bears");
    }
}
