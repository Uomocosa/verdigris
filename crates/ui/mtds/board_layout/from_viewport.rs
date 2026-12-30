use crate::layout;

pub fn from_viewport(width: f32, height: f32) -> layout::BoardLayout {
    let orientation = if width >= height {
        layout::Orientation::Landscape
    } else {
        layout::Orientation::Portrait
    };
    let scale = ((width / layout::DESIGN_WIDTH).min(height / layout::DESIGN_HEIGHT))
        .clamp(0.01, layout::MAX_BOARD_SCALE);
    let row_order_mine = match orientation {
        layout::Orientation::Landscape => vec![
            layout::FieldRow::Creatures,
            layout::FieldRow::Lands,
            layout::FieldRow::Other,
        ],
        layout::Orientation::Portrait => {
            vec![layout::FieldRow::Creatures, layout::FieldRow::Lands]
        }
    };
    let hand_visible_max = match orientation {
        layout::Orientation::Landscape => layout::LANDSCAPE_HAND_VISIBLE_MAX,
        layout::Orientation::Portrait => layout::PORTRAIT_HAND_VISIBLE_MAX,
    };
    let table_scale = match orientation {
        layout::Orientation::Landscape => scale,
        layout::Orientation::Portrait => ((width / layout::DESIGN_HEIGHT)
            .min(height / layout::DESIGN_WIDTH))
        .clamp(0.01, layout::MAX_BOARD_SCALE),
    };
    layout::BoardLayout {
        orientation,
        viewport_width: width,
        viewport_height: height,
        scale,
        table_scale,
        row_order_mine,
        hand_visible_max,
        piles_corner: layout::Corner::BottomLeft,
        group_identical_lands: true,
        pile_height: layout::PILE_CARD_HEIGHT * scale,
        fan_width: layout::HAND_FAN_WIDTH_DESIGN * scale,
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
        assert_eq!(layout.scale, 1.0);
        assert_eq!(layout.table_scale, 1.0);
        let portrait = from_viewport(800.0, 1280.0);
        assert_eq!(portrait.scale, 0.625);
        assert_eq!(portrait.table_scale, 1.0);
        assert_eq!(layout.pile_height, layout::PILE_CARD_HEIGHT);
        assert!(layout.group_identical_lands);
    }

    #[rstest]
    #[case(1280.0, 800.0, layout::Orientation::Landscape, 1.0)]
    #[case(1920.0, 1080.0, layout::Orientation::Landscape, 1.35)]
    #[case(2560.0, 1080.0, layout::Orientation::Landscape, 1.35)]
    #[case(1024.0, 768.0, layout::Orientation::Landscape, 0.8)]
    #[case(800.0, 1280.0, layout::Orientation::Portrait, 0.625)]
    #[case(5120.0, 3200.0, layout::Orientation::Landscape, 2.0)]
    fn from_viewport_scales_to_fit_the_design(
        #[case] width: f32,
        #[case] height: f32,
        #[case] orientation: layout::Orientation,
        #[case] scale: f32,
    ) {
        let layout = from_viewport(width, height);
        assert_eq!(layout.orientation, orientation);
        assert!(
            (layout.scale - scale).abs() < 0.001,
            "scale {}",
            layout.scale
        );
        assert_eq!(layout.viewport_width, width);
        assert_eq!(layout.viewport_height, height);
    }
}
