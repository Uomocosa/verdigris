use gpui::{AnyElement, IntoElement, ParentElement as _, Styled, div, px, rgb, rgba};

use crate::cards;

pub fn upright_counter_plate(view: &cards::BattlefieldCard, scale: f32) -> Option<AnyElement> {
    let labels = view.card.counter_labels();
    if labels.is_empty() {
        return None;
    }
    let text = labels
        .iter()
        .map(|counter| format!("{} ×{}", counter.label, counter.amount))
        .collect::<Vec<_>>()
        .join(", ");
    Some(
        div()
            .absolute()
            .top(px(2.0 * scale))
            .left(px(2.0 * scale))
            .px(px(4.0 * scale))
            .py(px(2.0 * scale))
            .rounded(px(4.0 * scale))
            .bg(rgba(cards::COUNTER_PLATE))
            .text_size(px(cards::CARD_REFERENCE_WIDTH
                * scale
                * cards::COUNTER_TEXT_RATIO))
            .text_color(rgb(0x00ff_ffff))
            .child(text)
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::layout;
    use crate::testing::PreviewCard;

    use super::upright_counter_plate;

    #[test]
    fn test_usage() {
        let width = layout::PREFERRED_FIELD_TILE_WIDTH;
        let height = layout::PREFERRED_FIELD_TILE_HEIGHT;
        let with_counter = cards::BattlefieldCard {
            card: PreviewCard::new((GRIZZLY_BEARS.definition)())
                .with_counter(PLUS_ONE_PLUS_ONE, 2)
                .build(),
            width,
            height,
            on_click: None,
        };
        let plain = cards::BattlefieldCard {
            card: PreviewCard::new((GRIZZLY_BEARS.definition)()).build(),
            width,
            height,
            on_click: None,
        };
        assert!(upright_counter_plate(&with_counter, 1.0).is_some());
        assert!(upright_counter_plate(&plain, 1.0).is_none());
    }
}
