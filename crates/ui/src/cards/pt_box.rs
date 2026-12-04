use atomic_delegate_macros::atomic_delegates;
use gpui::AnyElement;

use crate::CardSnapshot;
use crate::cards;

pub struct PtBox {
    pub width: f32,
    pub card: CardSnapshot,
}

#[atomic_delegates]
impl PtBox {
    #[must_use]
    pub fn element(&self) -> AnyElement {}
}

impl PtBox {
    #[must_use]
    pub fn text_color(card: &CardSnapshot) -> u32 {
        if card.is_buffed() {
            cards::BUFFED_TEXT
        } else if card.is_weakened() {
            cards::WEAKENED_TEXT
        } else {
            cards::INK
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::PtBox;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_current_power_toughness(4, 4)
            .build();
        let view = PtBox {
            width: cards::CARD_REFERENCE_WIDTH,
            card,
        };
        assert_eq!(PtBox::text_color(&view.card), cards::BUFFED_TEXT);
    }
}
