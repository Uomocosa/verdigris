use atomic_delegate_macros::atomic_delegates;

use crate::CardView;
use crate::layout;

#[derive(Clone, Debug, PartialEq)]
pub struct BoardLayout {
    pub orientation: layout::Orientation,
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub scale: f32,
    pub row_order_mine: Vec<layout::FieldRow>,
    pub piles_corner: layout::Corner,
    pub group_identical_lands: bool,
    pub pile_height: f32,
    pub fan_width: f32,
    pub hand_card_width_design: f32,
    pub hand_card_height_design: f32,
    pub hand_hover_scale: f32,
    pub hand_hover_lift_design: f32,
    pub hand_top_design: f32,
}

#[atomic_delegates]
impl BoardLayout {
    #[must_use]
    pub fn from_viewport(width: f32, height: f32) -> Self {}
}

#[atomic_delegates]
impl BoardLayout {
    #[must_use]
    pub fn point(
        &self,
        design_x: f32,
        design_y: f32,
        horizontal: layout::HorizontalAnchor,
        vertical: layout::VerticalAnchor,
    ) -> layout::Point {
    }

    #[must_use]
    pub fn avatar_rect(&self, is_opponent: bool) -> layout::Rect {}

    #[must_use]
    pub fn pile_rect(&self, is_opponent: bool, is_graveyard: bool) -> layout::Rect {}

    #[must_use]
    pub fn hand_card_rect(&self, index: usize, count: usize) -> layout::Rect {}

    #[must_use]
    pub fn opponent_hand_card_rect(&self, index: usize, count: usize) -> layout::Rect {}

    #[must_use]
    pub fn row_top_y(&self, row: layout::FieldRow, is_opponent: bool) -> f32 {}

    #[must_use]
    pub fn slot_design_width(&self, row: layout::FieldRow, slot: &layout::FieldSlot) -> f32 {}

    #[must_use]
    pub fn field_card_size(&self, row: layout::FieldRow) -> (f32, f32) {}

    #[must_use]
    pub fn row_layout(
        &self,
        row: layout::FieldRow,
        is_opponent: bool,
        slot_widths_design: &[f32],
    ) -> (f32, f32, f32) {
    }

    #[must_use]
    pub fn midline_y(&self) -> f32 {}

    #[must_use]
    pub fn midline_range(&self) -> (f32, f32) {}

    #[must_use]
    pub fn right_column_x(&self) -> f32 {}

    #[must_use]
    pub fn info_button_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn new_game_button_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn turn_text_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn main_button_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn pass_button_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn attack_button_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn prompt_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn toast_rect(&self) -> layout::Rect {}

    #[must_use]
    pub fn rows(
        &self,
        battlefield: &[CardView],
    ) -> Vec<(layout::FieldRow, Vec<layout::FieldSlot>)> {
    }
}

#[cfg(test)]
mod tests {
    use super::BoardLayout;
    use crate::View;
    use crate::layout;
    use crate::layout::Rect;
    use crate::testing;

    #[test]
    fn test_usage() {
        let layout = BoardLayout {
            orientation: layout::Orientation::Landscape,
            viewport_width: 1280.0,
            viewport_height: 800.0,
            scale: 1.0,
            row_order_mine: vec![
                layout::FieldRow::Creatures,
                layout::FieldRow::Other,
                layout::FieldRow::Lands,
            ],
            piles_corner: layout::Corner::BottomLeft,
            group_identical_lands: true,
            pile_height: layout::PILE_CARD_HEIGHT,
            fan_width: layout::HAND_FAN_WIDTH_DESIGN,
            hand_card_width_design: layout::HAND_CARD_WIDTH_DESIGN,
            hand_card_height_design: layout::HAND_CARD_HEIGHT_DESIGN,
            hand_hover_scale: layout::HAND_HOVER_SCALE,
            hand_hover_lift_design: layout::HAND_HOVER_LIFT_DESIGN,
            hand_top_design: layout::HAND_TOP_DESIGN,
        };
        assert_eq!(layout.orientation, layout::Orientation::Landscape);
        assert_eq!(layout.row_order_mine.len(), 3);
        assert_eq!(layout.fan_width, layout::HAND_FAN_WIDTH_DESIGN);
    }

    #[test]
    fn busy_board_parts_do_not_overlap_at_the_design_sizes() {
        let overlaps = |a: &Rect, b: &Rect| {
            a.x < b.x + b.width
                && b.x < a.x + a.width
                && a.y < b.y + b.height
                && b.y < a.y + a.height
        };
        for (width, height) in [
            (1280.0, 800.0),
            (1920.0, 1080.0),
            (2560.0, 1080.0),
            (1024.0, 768.0),
            (800.0, 1280.0),
            (1080.0, 1920.0),
            (720.0, 1600.0),
            (900.0, 1000.0),
        ] {
            let layout = BoardLayout::from_viewport(width, height);
            for state in [
                testing::PreviewBoardState::BusyBoard,
                testing::PreviewBoardState::BusyBoardMany,
            ] {
                let mut host = testing::engine_for_preview(state);
                let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
                for (side, player) in board.players.iter().enumerate() {
                    let is_opponent = side == 1;
                    let placed =
                        testing::board_part_rects(&layout, &player.battlefield, is_opponent);
                    for (index, _) in player.hand.iter().enumerate() {
                        let rect = if is_opponent {
                            layout.opponent_hand_card_rect(index, player.hand.len())
                        } else {
                            layout.hand_card_rect(index, player.hand.len())
                        };
                        for other in &placed {
                            assert!(
                                !overlaps(&rect, other),
                                "{state:?} hand card {index} overlaps a placed part at \
                                 {width}x{height}: {rect:?} vs {other:?}"
                            );
                        }
                    }
                    for rect in &placed {
                        assert!(
                            rect.x >= 0.0
                                && rect.y >= 0.0
                                && rect.x + rect.width <= width
                                && rect.y + rect.height <= height,
                            "{state:?} part outside the window at {width}x{height}: {rect:?}"
                        );
                    }
                    for (left_index, left) in placed.iter().enumerate() {
                        for right in placed.iter().skip(left_index + 1) {
                            if overlaps(left, right) {
                                let overlap_w = (left.x + left.width).min(right.x + right.width)
                                    - left.x.max(right.x);
                                let overlap_h = (left.y + left.height).min(right.y + right.height)
                                    - left.y.max(right.y);
                                let corner_only = overlap_w <= 4.0 * layout.scale
                                    || overlap_h <= 4.0 * layout.scale;
                                assert!(
                                    corner_only,
                                    "{state:?} parts overlap at {width}x{height}: \
                                     {left:?} vs {right:?} (depth {overlap_w} x {overlap_h})"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
