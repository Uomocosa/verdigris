use crate::layout;

pub fn slot_design_width(_layout: &layout::BoardLayout, slot: &layout::FieldSlot) -> f32 {
    let (top, count) = match slot {
        layout::FieldSlot::Single(card) => (card, 1),
        layout::FieldSlot::Group { top, count } => (top, *count),
    };
    let base = if top.is_tapped() {
        let radians = layout::TAPPED_CARD_DEG.to_radians();
        layout::FIELD_CARD_WIDTH.mul_add(radians.cos(), layout::FIELD_CARD_HEIGHT * radians.sin())
    } else {
        layout::FIELD_CARD_WIDTH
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
    use crate::layout::{BoardLayout, FieldSlot};
    use crate::testing::{CardPreviewState, PreviewCard, card_snapshot_for_preview};
    use verdigris_rule_engine::testing::FOREST;

    #[test]
    fn test_usage() {
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let forest = card_snapshot_for_preview(CardPreviewState::UntappedForest);
        let single = FieldSlot::Single(forest.clone());
        assert_eq!(slot_design_width(&layout, &single), 161.0);
        let pile = FieldSlot::Group {
            top: forest.clone(),
            count: 5,
        };
        assert_eq!(slot_design_width(&layout, &pile), 189.0);
        let pair = FieldSlot::Group {
            top: forest,
            count: 2,
        };
        assert_eq!(slot_design_width(&layout, &pair), 181.0);
        let tapped = PreviewCard::new((FOREST.definition)()).tapped().build();
        let tapped_width = slot_design_width(&layout, &FieldSlot::Single(tapped));
        assert!(tapped_width > 161.0, "tapped width {tapped_width}");
    }
}
