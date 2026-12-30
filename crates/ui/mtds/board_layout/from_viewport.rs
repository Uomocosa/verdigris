use crate::layout;

pub fn from_viewport(width: f32, height: f32) -> layout::BoardLayout {
    let orientation = if width >= height {
        layout::Orientation::Landscape
    } else {
        layout::Orientation::Portrait
    };
    let (
        scale,
        hand_card_width_design,
        hand_card_height_design,
        hand_hover_scale,
        hand_hover_lift_design,
        hand_top_design,
        fan_width_design,
    ) = match orientation {
        layout::Orientation::Landscape => (
            ((width / layout::DESIGN_WIDTH).min(height / layout::DESIGN_HEIGHT))
                .clamp(0.01, layout::MAX_BOARD_SCALE),
            layout::HAND_CARD_WIDTH_DESIGN,
            layout::HAND_CARD_HEIGHT_DESIGN,
            layout::HAND_HOVER_SCALE,
            layout::HAND_HOVER_LIFT_DESIGN,
            layout::HAND_TOP_DESIGN,
            layout::HAND_FAN_WIDTH_DESIGN,
        ),
        layout::Orientation::Portrait => (
            ((width / layout::PORTRAIT_DESIGN_WIDTH).min(height / layout::PORTRAIT_DESIGN_HEIGHT))
                .clamp(0.01, layout::MAX_BOARD_SCALE),
            layout::PORTRAIT_HAND_CARD_WIDTH_DESIGN,
            layout::PORTRAIT_HAND_CARD_HEIGHT_DESIGN,
            layout::PORTRAIT_HAND_HOVER_SCALE,
            layout::PORTRAIT_HAND_HOVER_LIFT_DESIGN,
            layout::PORTRAIT_HAND_TOP_DESIGN,
            layout::PORTRAIT_HAND_FAN_WIDTH_DESIGN,
        ),
    };
    layout::BoardLayout {
        orientation,
        viewport_width: width,
        viewport_height: height,
        scale,
        row_order_mine: vec![
            layout::FieldRow::Creatures,
            layout::FieldRow::Lands,
            layout::FieldRow::Other,
        ],
        piles_corner: layout::Corner::BottomLeft,
        group_identical_lands: true,
        pile_height: layout::PILE_CARD_HEIGHT * scale,
        fan_width: fan_width_design * scale,
        hand_card_width_design,
        hand_card_height_design,
        hand_hover_scale,
        hand_hover_lift_design,
        hand_top_design,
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
        assert_eq!(
            layout.hand_card_width_design,
            layout::HAND_CARD_WIDTH_DESIGN
        );
        assert_eq!(layout.hand_hover_scale, 1.25);
        let portrait = from_viewport(800.0, 1280.0);
        assert_eq!(portrait.scale, 1.0);
        assert_eq!(
            portrait.hand_card_width_design,
            layout::PORTRAIT_HAND_CARD_WIDTH_DESIGN
        );
        assert_eq!(portrait.hand_card_height_design, 257.0);
        assert_eq!(portrait.hand_hover_scale, 1.15);
        assert_eq!(portrait.hand_top_design, 1022.0);
        assert_eq!(portrait.fan_width, layout::PORTRAIT_HAND_FAN_WIDTH_DESIGN);
        assert_eq!(layout.pile_height, layout::PILE_CARD_HEIGHT);
        assert!(layout.group_identical_lands);
    }

    #[rstest]
    #[case(1280.0, 800.0, layout::Orientation::Landscape, 1.0)]
    #[case(1920.0, 1080.0, layout::Orientation::Landscape, 1.35)]
    #[case(2560.0, 1080.0, layout::Orientation::Landscape, 1.35)]
    #[case(1024.0, 768.0, layout::Orientation::Landscape, 0.8)]
    #[case(800.0, 1280.0, layout::Orientation::Portrait, 1.0)]
    #[case(1080.0, 1920.0, layout::Orientation::Portrait, 1.35)]
    #[case(720.0, 1600.0, layout::Orientation::Portrait, 0.9)]
    #[case(900.0, 1000.0, layout::Orientation::Portrait, 0.78125)]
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
