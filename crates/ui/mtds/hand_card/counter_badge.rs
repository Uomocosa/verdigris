use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::CounterSnapshot;
use crate::cards;

pub fn counter_badge(labels: &[CounterSnapshot], width: f32) -> Option<AnyElement> {
    if labels.is_empty() {
        return None;
    }
    let scale = width / cards::CARD_REFERENCE_WIDTH;
    let text = labels
        .iter()
        .map(|counter| format!("{} ×{}", counter.label, counter.amount))
        .collect::<Vec<_>>()
        .join(", ");
    Some(
        div()
            .absolute()
            .top(px(2.0 * scale))
            .right(px(2.0 * scale))
            .px(px(4.0 * scale))
            .py(px(2.0 * scale))
            .rounded(px(4.0 * scale))
            .bg(rgba(cards::COUNTER_PLATE))
            .text_size(px(width * cards::COUNTER_TEXT_RATIO))
            .text_color(rgb(0x00ff_ffff))
            .child(text)
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use crate::CounterSnapshot;
    use crate::cards;

    use super::counter_badge;

    #[test]
    fn test_usage() {
        let labels = [CounterSnapshot {
            label: "+1/+1".to_owned(),
            amount: 2,
        }];
        let badge = counter_badge(&labels, cards::CARD_REFERENCE_WIDTH);
        assert!(badge.is_some());
        assert!(counter_badge(&[], cards::CARD_REFERENCE_WIDTH).is_none());
    }
}
