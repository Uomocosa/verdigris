use crate::layout;

pub fn row_top_y(layout: &layout::BoardLayout, row: layout::FieldRow, is_opponent: bool) -> f32 {
    let (design_y, vertical) = match layout.orientation {
        layout::Orientation::Landscape => match row {
            layout::FieldRow::Creatures if is_opponent => {
                (layout::OPPONENT_CREATURE_ROW_Y, layout::VerticalAnchor::Top)
            }
            layout::FieldRow::Creatures => {
                (layout::OWN_CREATURE_ROW_Y, layout::VerticalAnchor::Bottom)
            }
            layout::FieldRow::Lands | layout::FieldRow::Other if is_opponent => {
                (layout::OPPONENT_BACK_ROW_Y, layout::VerticalAnchor::Top)
            }
            layout::FieldRow::Lands | layout::FieldRow::Other => {
                (layout::OWN_BACK_ROW_Y, layout::VerticalAnchor::Bottom)
            }
        },
        layout::Orientation::Portrait => match row {
            layout::FieldRow::Creatures if is_opponent => (
                layout::PORTRAIT_OPPONENT_CREATURE_ROW_Y,
                layout::VerticalAnchor::Top,
            ),
            layout::FieldRow::Creatures => (
                layout::PORTRAIT_OWN_CREATURE_ROW_Y,
                layout::VerticalAnchor::Bottom,
            ),
            layout::FieldRow::Lands | layout::FieldRow::Other if is_opponent => (
                layout::PORTRAIT_OPPONENT_BACK_ROW_Y,
                layout::VerticalAnchor::Top,
            ),
            layout::FieldRow::Lands | layout::FieldRow::Other => (
                layout::PORTRAIT_OWN_BACK_ROW_Y,
                layout::VerticalAnchor::Bottom,
            ),
        },
    };
    layout.point(0.0, design_y, layout::HorizontalAnchor::Left, vertical).y
}

#[cfg(test)]
mod tests {
    use super::row_top_y;
    use crate::layout::{BoardLayout, FieldRow};

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(row_top_y(&layout, FieldRow::Lands, true), 24.0);
        assert_eq!(row_top_y(&layout, FieldRow::Creatures, true), 164.0);
        assert_eq!(row_top_y(&layout, FieldRow::Creatures, false), 312.0);
        assert_eq!(row_top_y(&layout, FieldRow::Lands, false), 452.0);
        assert_eq!(row_top_y(&layout, FieldRow::Other, false), 452.0);
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(row_top_y(&portrait, FieldRow::Lands, true), 46.0);
        assert_eq!(row_top_y(&portrait, FieldRow::Creatures, true), 186.0);
        assert_eq!(row_top_y(&portrait, FieldRow::Creatures, false), 578.0);
        assert_eq!(row_top_y(&portrait, FieldRow::Other, false), 752.0);
        assert_eq!(row_top_y(&portrait, FieldRow::Lands, false), 752.0);
    }
}
