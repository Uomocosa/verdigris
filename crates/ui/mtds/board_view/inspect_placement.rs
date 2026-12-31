use crate::cards;
use crate::constants;
use crate::layout;
use crate::{BoardView, CardView, View};

pub fn inspect_placement(
    card: &CardView,
    layout: &layout::BoardLayout,
    board: &View,
) -> Option<layout::Rect> {
    match layout.orientation {
        layout::Orientation::Landscape => {
            let panel_width = cards::INSPECT_CARD_WIDTH;
            let panel_height = cards::HandCard::height_for(panel_width);
            Some(layout::Rect {
                x: layout.viewport_width - 16.0 - panel_width,
                y: (layout.viewport_height - panel_height) * 0.5,
                width: panel_width,
                height: panel_height,
            })
        }
        layout::Orientation::Portrait => {
            let in_hand = board
                .players
                .iter()
                .any(|player| player.hand.iter().any(|held| held.id == card.id));
            if in_hand {
                return None;
            }
            let scale = layout.scale;
            let panel_width = constants::PORTRAIT_INSPECT_CARD_WIDTH * scale;
            let panel_height = cards::HandCard::height_for(panel_width);
            let hovered = BoardView::hovered_rect(board, layout, card);
            let centre_x = BoardView::hovered_centre(board, layout, card).x;
            let margin = 24.0 * scale;
            let left = if centre_x <= layout.viewport_width * 0.5 {
                layout.viewport_width - margin - panel_width
            } else {
                margin
            };
            let max_top = (layout.viewport_height - margin - panel_height).max(margin);
            let preferred_top =
                panel_height.mul_add(-0.5, layout.midline_y()).clamp(margin, max_top);
            let overlaps = |top: f32| {
                left < hovered.x + hovered.width
                    && hovered.x < left + panel_width
                    && top < hovered.y + hovered.height
                    && hovered.y < top + panel_height
            };
            let mut top = preferred_top;
            if overlaps(top) {
                let up_top = margin.mul_add(-1.0, hovered.y) - panel_height;
                let down_top = margin.mul_add(1.0, hovered.y + hovered.height);
                let candidates = [up_top, down_top]
                    .into_iter()
                    .filter(|candidate| {
                        *candidate >= margin && *candidate <= max_top && !overlaps(*candidate)
                    })
                    .min_by(|left_candidate, right_candidate| {
                        (left_candidate - preferred_top)
                            .abs()
                            .partial_cmp(&(right_candidate - preferred_top).abs())
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                if let Some(candidate) = candidates {
                    top = candidate;
                }
            }
            Some(layout::Rect {
                x: left,
                y: top,
                width: panel_width,
                height: panel_height,
            })
        }
    }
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

    use super::inspect_placement;

    #[test]
    fn test_usage() {
        let card = testing::card_view_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let placement = inspect_placement(&card, &layout, &view.view).expect("a placement");
        assert_eq!(placement.width, cards::INSPECT_CARD_WIDTH);
    }

    #[test]
    fn portrait_hand_card_gets_no_enlarged_card() {
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let held =
            board.players.first().expect("two players").hand.first().expect("a hand card").clone();
        assert_eq!(inspect_placement(&held, &layout, &board), None);
    }

    #[test]
    fn landscape_hand_card_keeps_its_enlarged_card() {
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let held =
            board.players.first().expect("two players").hand.first().expect("a hand card").clone();
        let placement = inspect_placement(&held, &layout, &board).expect("a placement");
        assert_eq!(placement.x, 1280.0 - 16.0 - 300.0);
        assert_eq!(
            placement.y,
            (800.0 - cards::HandCard::height_for(300.0)) * 0.5
        );
    }

    #[test]
    fn portrait_field_card_panel_is_300_wide_on_the_midline_away_from_it() {
        let overlaps = |a: &layout::Rect, b: &layout::Rect| {
            a.x < b.x + b.width
                && b.x < a.x + a.width
                && a.y < b.y + b.height
                && b.y < a.y + a.height
        };
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let own = board.players.first().expect("two players");
        let creature = own
            .battlefield
            .iter()
            .filter(|card| card.is_creature())
            .max_by(|left, right| {
                BoardView::hovered_centre(&board, &layout, left)
                    .x
                    .partial_cmp(&BoardView::hovered_centre(&board, &layout, right).x)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .expect("own creature");
        let placement = inspect_placement(creature, &layout, &board).expect("a placement");
        assert_eq!(placement.width, constants::PORTRAIT_INSPECT_CARD_WIDTH);
        let panel_height = cards::HandCard::height_for(placement.width);
        assert_eq!(placement.height, panel_height);
        assert!((panel_height.mul_add(0.5, placement.y) - layout.midline_y()).abs() < 0.01);
        assert_eq!(placement.x, 24.0);
        assert!(placement.x >= 0.0 && placement.x + placement.width <= 800.0);
        assert!(placement.y >= 0.0 && placement.y + placement.height <= 1280.0);
        let hovered = BoardView::hovered_rect(&board, &layout, creature);
        assert!(
            !overlaps(&placement, &hovered),
            "{placement:?} vs {hovered:?}"
        );
    }

    #[test]
    fn portrait_opponent_card_panel_sits_on_the_right() {
        let overlaps = |a: &layout::Rect, b: &layout::Rect| {
            a.x < b.x + b.width
                && b.x < a.x + a.width
                && a.y < b.y + b.height
                && b.y < a.y + a.height
        };
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let opponent = board.players.get(1).expect("two players");
        let creature = opponent
            .battlefield
            .iter()
            .filter(|card| card.is_creature())
            .min_by(|left, right| {
                BoardView::hovered_centre(&board, &layout, left)
                    .x
                    .partial_cmp(&BoardView::hovered_centre(&board, &layout, right).x)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .expect("opponent creature");
        let placement = inspect_placement(creature, &layout, &board).expect("a placement");
        assert_eq!(
            placement.x,
            800.0 - 24.0 - constants::PORTRAIT_INSPECT_CARD_WIDTH
        );
        let hovered = BoardView::hovered_rect(&board, &layout, creature);
        assert!(
            !overlaps(&placement, &hovered),
            "{placement:?} vs {hovered:?}"
        );
    }

    #[test]
    fn portrait_panel_moves_up_when_it_would_cover_the_hovered_card() {
        let overlaps = |a: &layout::Rect, b: &layout::Rect| {
            a.x < b.x + b.width
                && b.x < a.x + a.width
                && a.y < b.y + b.height
                && b.y < a.y + a.height
        };
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let mut board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let creature = board
            .players
            .first()
            .expect("two players")
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("own creature")
            .clone();
        for (side, player) in board.players.iter_mut().enumerate() {
            if side == 0 {
                player.battlefield.retain(|card| card.id == creature.id);
            } else {
                player.battlefield.clear();
            }
            player.hand.clear();
            player.graveyard.clear();
            player.library.clear();
        }
        let hovered = BoardView::hovered_rect(&board, &layout, &creature);
        let placement = inspect_placement(&creature, &layout, &board).expect("a placement");
        assert!(
            !overlaps(&placement, &hovered),
            "{placement:?} vs {hovered:?}"
        );
        assert_eq!(placement.y, hovered.y - 24.0 - placement.height);
        assert!(placement.y >= 24.0);
    }

    #[test]
    fn portrait_panel_moves_down_when_up_would_leave_the_window() {
        let overlaps = |a: &layout::Rect, b: &layout::Rect| {
            a.x < b.x + b.width
                && b.x < a.x + a.width
                && a.y < b.y + b.height
                && b.y < a.y + a.height
        };
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let mut board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let creature = board
            .players
            .get(1)
            .expect("two players")
            .battlefield
            .iter()
            .find(|card| card.is_creature())
            .expect("opponent creature")
            .clone();
        for (side, player) in board.players.iter_mut().enumerate() {
            if side == 1 {
                player.battlefield.retain(|card| card.id == creature.id);
            } else {
                player.battlefield.clear();
            }
            player.hand.clear();
            player.graveyard.clear();
            player.library.clear();
        }
        let hovered = BoardView::hovered_rect(&board, &layout, &creature);
        let placement = inspect_placement(&creature, &layout, &board).expect("a placement");
        assert!(
            !overlaps(&placement, &hovered),
            "{placement:?} vs {hovered:?}"
        );
        assert_eq!(placement.y, hovered.y + hovered.height + 24.0);
        assert!(placement.y + placement.height <= 1280.0 - 24.0);
    }
}
