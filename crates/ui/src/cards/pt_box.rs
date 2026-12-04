use atomic_delegate_macros::atomic_delegates;
use gpui::AnyElement;

use crate::CardSnapshot;
use crate::cards;

pub struct PtBox {
    pub width: f32,
    pub height: f32,
    pub corner_radius: f32,
    pub border_width: f32,
    pub text_size: f32,
    pub bottom_inset: f32,
    pub right_inset: f32,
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
        let width = cards::CARD_REFERENCE_WIDTH;
        let frame_inset = width * (cards::FRAME_PADDING_RATIO + cards::RIM_WIDTH_RATIO);
        let view = PtBox {
            width: width * cards::PT_WIDTH_RATIO,
            height: width * cards::PT_HEIGHT_RATIO,
            corner_radius: width * cards::PT_RADIUS_RATIO,
            border_width: width * cards::RIM_WIDTH_RATIO,
            text_size: width * cards::PT_TEXT_RATIO,
            bottom_inset: width.mul_add(cards::PT_BOTTOM_INSET_RATIO, frame_inset),
            right_inset: frame_inset,
            card,
        };
        assert_eq!(PtBox::text_color(&view.card), cards::BUFFED_TEXT);
    }
}
