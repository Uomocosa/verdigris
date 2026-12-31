use crate::layout;
use crate::{BoardSnapshot, BoardView, CardSnapshot};

pub fn hovered_centre(
    board: &BoardSnapshot,
    layout: &layout::BoardLayout,
    card: &CardSnapshot,
) -> layout::Point {
    let rect = BoardView::hovered_rect(board, layout, card);
    layout::Point {
        x: rect.width.mul_add(0.5, rect.x),
        y: rect.height.mul_add(0.5, rect.y),
    }
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;

    use super::hovered_centre;

    #[test]
    fn test_usage() {
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = host.snapshot(0);
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let own = board.players.first().expect("two players");
        let creature = own
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("own creature");
        let centre = hovered_centre(&board, &layout, creature);
        assert!(
            (centre.y - 123.2_f32.mul_add(0.5, 578.0)).abs() < 0.01,
            "{}",
            centre.y
        );
        assert!(centre.x > 0.0 && centre.x < 800.0);
    }
}
