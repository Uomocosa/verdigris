use crate::layout;

pub fn slot_design_width(
    layout: &layout::BoardLayout,
    row: layout::FieldRow,
    slot: &layout::FieldSlot,
) -> f32 {
    let (top, count) = match slot {
        layout::FieldSlot::Single(card) => (card, 1),
        layout::FieldSlot::Group { top, count } => (top, *count),
    };
    let (card_w, card_h) = layout.field_card_size(row);
    let base = if top.is_tapped() {
        let radians = layout::TAPPED_CARD_DEG.to_radians();
        card_w.mul_add(radians.cos(), card_h * radians.sin())
    } else {
        card_w
    };
    if count <= 1 {
        return base;
    }
    if count == 2 {
        return layout::LAND_PAIR_STEP_X + base;
    }
    let steps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(u16::MAX));
    layout::LAND_PILE_STEP_X.mul_add(steps, base)
}

#[cfg(test)]
mod tests {
    use super::slot_design_width;
    use crate::layout::{BoardLayout, FieldRow, FieldSlot};
    use crate::testing::{CardPreviewState, PreviewCard, card_snapshot_for_preview};
    use verdigris_rule_engine::testing::FOREST;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let forest = card_snapshot_for_preview(CardPreviewState::UntappedForest);
        let single = FieldSlot::Single(forest.clone());
        assert_eq!(slot_design_width(&layout, FieldRow::Lands, &single), 161.0);
        let pile = FieldSlot::Group {
            top: forest.clone(),
            count: 5,
        };
        assert_eq!(slot_design_width(&layout, FieldRow::Lands, &pile), 189.0);
        let pair = FieldSlot::Group {
            top: forest,
            count: 2,
        };
        assert_eq!(slot_design_width(&layout, FieldRow::Lands, &pair), 181.0);
        let tapped = PreviewCard::new((FOREST.definition)()).tapped().build();
        let tapped_width = slot_design_width(&layout, FieldRow::Lands, &FieldSlot::Single(tapped));
        assert!(tapped_width > 161.0, "tapped width {tapped_width}");
        let portrait = BoardLayout::from_viewport(800.0, 1280.0);
        assert_eq!(
            slot_design_width(&portrait, FieldRow::Creatures, &single),
            156.8
        );
        assert_eq!(
            slot_design_width(&portrait, FieldRow::Lands, &single),
            128.8
        );
    }
}
