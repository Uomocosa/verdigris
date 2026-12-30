use crate::layout;

pub fn row_layout(
    layout: &layout::BoardLayout,
    row: layout::FieldRow,
    is_opponent: bool,
    slot_widths_design: &[f32],
) -> (f32, f32, f32) {
    if slot_widths_design.is_empty() {
        return (1.0, 0.0, 0.0);
    }
    let (group_start, group_end, horizontal) = match row {
        layout::FieldRow::Creatures => (
            layout::OWN_BACK_LEFT_X,
            layout::DESIGN_WIDTH - layout::OWN_BACK_LEFT_X,
            layout::HorizontalAnchor::Centre,
        ),
        layout::FieldRow::Lands => {
            let start = if is_opponent {
                layout::OPPONENT_BACK_LEFT_X
            } else {
                layout::OWN_BACK_LEFT_X
            };
            (
                start,
                layout::BACK_LEFT_END_X,
                layout::HorizontalAnchor::Left,
            )
        }
        layout::FieldRow::Other => (
            layout::BACK_RIGHT_X,
            layout::BACK_RIGHT_END_X,
            layout::HorizontalAnchor::Right,
        ),
    };
    let available = group_end - group_start;
    let total_width: f32 = slot_widths_design.iter().sum();
    let gaps =
        f32::from(u16::try_from(slot_widths_design.len().saturating_sub(1)).unwrap_or(u16::MAX));
    let needed = layout::FIELD_TILE_GAP.mul_add(gaps, total_width);
    let factor = (available / needed).clamp(layout::MIN_ROW_SCALE, 1.0);
    let gap_design = if needed * factor <= available {
        layout::FIELD_TILE_GAP * factor
    } else if gaps > 0.0 {
        (total_width.mul_add(-factor, available) / gaps)
            .max(layout::FIELD_CARD_WIDTH.mul_add(-0.9, factor))
    } else {
        0.0
    };
    let span = gap_design.mul_add(gaps, total_width * factor);
    let start_design = match row {
        layout::FieldRow::Creatures => span.mul_add(-0.5, layout::BOARD_CENTRE_X),
        _ => group_start,
    };
    let first_left = layout.point(start_design, 0.0, horizontal, layout::VerticalAnchor::Top).x;
    (factor, gap_design * layout.scale, first_left)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::row_layout;
    use crate::layout::{BoardLayout, FieldRow};

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let (factor, gap, first_left) = row_layout(
            &layout,
            FieldRow::Creatures,
            false,
            &[161.0, 161.0, 161.0, 161.0],
        );
        assert_eq!(factor, 1.0);
        assert_eq!(gap, 14.0);
        assert_eq!(first_left, 297.0);
    }

    #[test]
    fn ten_creatures_shrink_the_row_as_a_whole() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let widths = [161.0; 10];
        let (factor, gap, first_left) = row_layout(&layout, FieldRow::Creatures, false, &widths);
        assert!((0.5..1.0).contains(&factor), "factor {factor}");
        let span = gap.mul_add(9.0, widths.iter().sum::<f32>() * factor);
        assert!(span <= 1192.0 + 0.01, "span {span}");
        assert!((span.mul_add(0.5, first_left) - 640.0).abs() < 0.01);
    }

    #[rstest]
    #[case(FieldRow::Lands, false, 44.0)]
    #[case(FieldRow::Lands, true, 72.0)]
    #[case(FieldRow::Other, false, 702.0)]
    #[case(FieldRow::Other, true, 702.0)]
    fn back_groups_start_at_their_design_edge(
        #[case] row: FieldRow,
        #[case] is_opponent: bool,
        #[case] expected_left: f32,
    ) {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let (_, _, first_left) = row_layout(&layout, row, is_opponent, &[161.0]);
        assert_eq!(first_left, expected_left);
    }

    #[test]
    fn a_row_past_half_size_overlaps_instead_of_shrinking_further() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let widths = [161.0; 20];
        let (factor, gap, _) = row_layout(&layout, FieldRow::Creatures, false, &widths);
        assert_eq!(factor, 0.5);
        assert!(gap < 0.0, "gap {gap}");
    }
}
