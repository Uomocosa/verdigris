use crate::layout;

pub const fn field_card_size(layout: &layout::BoardLayout, row: layout::FieldRow) -> (f32, f32) {
    match layout.orientation {
        layout::Orientation::Landscape => (layout::FIELD_CARD_WIDTH, layout::FIELD_CARD_HEIGHT),
        layout::Orientation::Portrait => match row {
            layout::FieldRow::Creatures => (
                layout::PORTRAIT_CREATURE_CARD_WIDTH,
                layout::PORTRAIT_CREATURE_CARD_HEIGHT,
            ),
            layout::FieldRow::Lands | layout::FieldRow::Other => (
                layout::PORTRAIT_BACK_CARD_WIDTH,
                layout::PORTRAIT_BACK_CARD_HEIGHT,
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::field_card_size;
    use crate::layout::{BoardLayout, FieldRow, Orientation};

    #[test]
    fn test_usage() {
        let landscape = BoardLayout::from_viewport(1280.0, 800.0);
        assert_eq!(landscape.orientation, Orientation::Landscape);
        assert_eq!(
            field_card_size(&landscape, FieldRow::Creatures),
            (161.0, 126.5)
        );
        assert_eq!(field_card_size(&landscape, FieldRow::Lands), (161.0, 126.5));
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(
            field_card_size(&portrait, FieldRow::Creatures),
            (156.8, 123.2)
        );
        assert_eq!(field_card_size(&portrait, FieldRow::Lands), (128.8, 101.2));
        assert_eq!(field_card_size(&portrait, FieldRow::Other), (128.8, 101.2));
    }
}
