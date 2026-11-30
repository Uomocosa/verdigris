use atomic_delegate_macros::atomic_delegates;

use crate::CardSnapshot;
use crate::layout;

#[derive(Clone, Debug, PartialEq)]
pub struct BoardLayout {
    pub orientation: layout::Orientation,
    pub row_order_mine: Vec<layout::FieldRow>,
    pub hand_visible_max: usize,
    pub piles_corner: layout::Corner,
    pub group_identical_lands: bool,
    pub pile_height: f32,
    pub fan_width: f32,
}

#[atomic_delegates]
impl BoardLayout {
    #[must_use]
    pub fn from_viewport(width: f32, height: f32) -> Self {}
}

#[atomic_delegates]
impl BoardLayout {
    #[must_use]
    pub fn rows(
        &self,
        battlefield: &[CardSnapshot],
    ) -> Vec<(layout::FieldRow, Vec<layout::FieldSlot>)> {
    }

    #[must_use]
    pub fn tile_scale(
        &self,
        slots_in_row: usize,
        row_count: usize,
        available_width: f32,
        available_height: f32,
    ) -> f32 {
    }
}

#[cfg(test)]
mod tests {
    use super::BoardLayout;
    use crate::layout;

    #[test]
    fn test_usage() {
        let layout = BoardLayout {
            orientation: layout::Orientation::Landscape,
            row_order_mine: vec![
                layout::FieldRow::Creatures,
                layout::FieldRow::Other,
                layout::FieldRow::Lands,
            ],
            hand_visible_max: 10,
            piles_corner: layout::Corner::BottomLeft,
            group_identical_lands: true,
            pile_height: layout::LANDSCAPE_PILE_HEIGHT,
            fan_width: layout::HAND_FAN_WIDTH,
        };
        assert_eq!(layout.orientation, layout::Orientation::Landscape);
        assert_eq!(layout.row_order_mine.len(), 3);
        assert_eq!(layout.pile_height, layout::LANDSCAPE_PILE_HEIGHT);
        assert_eq!(layout.fan_width, layout::HAND_FAN_WIDTH);
    }
}
