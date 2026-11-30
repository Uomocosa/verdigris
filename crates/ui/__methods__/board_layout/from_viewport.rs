use crate::layout;

pub fn from_viewport(width: f32, height: f32) -> layout::BoardLayout {
    let orientation = if width >= height {
        layout::Orientation::Landscape
    } else {
        layout::Orientation::Portrait
    };
    let row_order_mine = match orientation {
        layout::Orientation::Landscape => vec![
            layout::FieldRow::Creatures,
            layout::FieldRow::Other,
            layout::FieldRow::Lands,
        ],
        layout::Orientation::Portrait => {
            vec![layout::FieldRow::Creatures, layout::FieldRow::Lands]
        }
    };
    let hand_visible_max = match orientation {
        layout::Orientation::Landscape => layout::LANDSCAPE_HAND_VISIBLE_MAX,
        layout::Orientation::Portrait => layout::PORTRAIT_HAND_VISIBLE_MAX,
    };
    let pile_height = match orientation {
        layout::Orientation::Landscape => layout::LANDSCAPE_PILE_HEIGHT,
        layout::Orientation::Portrait => layout::PORTRAIT_PILE_HEIGHT,
    };
    let fan_width = (width - 64.0).clamp(1.0, layout::HAND_FAN_WIDTH);
    layout::BoardLayout {
        orientation,
        row_order_mine,
        field_tile_width: layout::PREFERRED_FIELD_TILE_WIDTH,
        hand_visible_max,
        piles_corner: layout::Corner::BottomLeft,
        group_identical_lands: true,
        pile_height,
        fan_width,
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::from_viewport;
    use crate::layout;

    #[test]
    fn test_usage() {
        let layout = from_viewport(1280.0, 800.0);
        assert_eq!(layout.orientation, layout::Orientation::Landscape);
        assert_eq!(layout.piles_corner, layout::Corner::BottomLeft);
        assert_eq!(layout.pile_height, layout::LANDSCAPE_PILE_HEIGHT);
        assert!(layout.group_identical_lands);
    }

    #[rstest]
    #[case(
        1280.0,
        800.0,
        layout::Orientation::Landscape,
        10,
        layout::LANDSCAPE_PILE_HEIGHT,
        900.0
    )]
    #[case(
        800.0,
        1280.0,
        layout::Orientation::Portrait,
        6,
        layout::PORTRAIT_PILE_HEIGHT,
        736.0
    )]
    #[case(
        800.0,
        800.0,
        layout::Orientation::Landscape,
        10,
        layout::LANDSCAPE_PILE_HEIGHT,
        736.0
    )]
    fn from_viewport_selects_orientation_and_hand_limit(
        #[case] width: f32,
        #[case] height: f32,
        #[case] orientation: layout::Orientation,
        #[case] hand_visible_max: usize,
        #[case] pile_height: f32,
        #[case] fan_width: f32,
    ) {
        let layout = from_viewport(width, height);
        let expected_rows = match orientation {
            layout::Orientation::Landscape => vec![
                layout::FieldRow::Creatures,
                layout::FieldRow::Other,
                layout::FieldRow::Lands,
            ],
            layout::Orientation::Portrait => {
                vec![layout::FieldRow::Creatures, layout::FieldRow::Lands]
            }
        };
        assert_eq!(layout.orientation, orientation);
        assert_eq!(layout.hand_visible_max, hand_visible_max);
        assert_eq!(layout.pile_height, pile_height);
        assert_eq!(layout.fan_width, fan_width);
        assert_eq!(layout.row_order_mine, expected_rows);
    }
}
