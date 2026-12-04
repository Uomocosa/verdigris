use gpui::AnyElement;

use crate::cards;

pub fn live_pt_box_element(view: &cards::BattlefieldCard, scale: f32) -> Option<AnyElement> {
    if !view.card.is_creature() || view.card.power_toughness().is_none() {
        return None;
    }
    let width = view.width;
    let frame_inset = (cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX) * scale;
    Some(
        cards::PtBox {
            width: width * cards::FIELD_PT_WIDTH_RATIO,
            height: width * cards::FIELD_PT_HEIGHT_RATIO,
            corner_radius: width * cards::PT_RADIUS_RATIO,
            border_width: cards::FIELD_RIM_PX * scale,
            text_size: width * cards::FIELD_PT_TEXT_RATIO,
            bottom_inset: frame_inset,
            right_inset: frame_inset,
            card: view.card.clone(),
        }
        .element(),
    )
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::FOREST;

    use crate::cards;
    use crate::layout;
    use crate::testing::{self, CardPreviewState, PreviewCard};

    use super::live_pt_box_element;

    #[test]
    fn test_usage() {
        let width = layout::PREFERRED_FIELD_TILE_WIDTH;
        let height = layout::PREFERRED_FIELD_TILE_HEIGHT;
        let bears = cards::BattlefieldCard {
            card: testing::card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears),
            width,
            height,
            on_click: None,
        };
        let forest = cards::BattlefieldCard {
            card: PreviewCard::new((FOREST.definition)()).build(),
            width,
            height,
            on_click: None,
        };
        assert!(live_pt_box_element(&bears, 1.0).is_some());
        assert!(live_pt_box_element(&forest, 1.0).is_none());
    }
}
