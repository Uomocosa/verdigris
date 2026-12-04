use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, BoxShadow};
use verdigris_rule_engine::cards::Color;

use crate::CardSnapshot;
use crate::cards;

pub struct CardFrame {
    pub width: f32,
    pub height: f32,
    pub corner_radius: f32,
    pub padding: f32,
    pub rim_width: f32,
    pub colors: Vec<Color>,
    pub shadows: Vec<BoxShadow>,
    pub children: Vec<AnyElement>,
}

#[atomic_delegates]
impl CardFrame {
    #[must_use]
    pub fn element(self) -> AnyElement {}

    #[must_use]
    pub fn actionable_shadows(card: &CardSnapshot) -> Vec<BoxShadow> {}
}

impl CardFrame {
    #[must_use]
    pub const fn frame_tint(colors: &[Color]) -> u32 {
        match colors {
            [] => cards::NEUTRAL_TINT,
            [Color::White] => cards::WHITE_TINT,
            [Color::Blue] => cards::BLUE_TINT,
            [Color::Black] => cards::BLACK_TINT,
            [Color::Red] => cards::RED_TINT,
            [Color::Green] => cards::GREEN_TINT,
            _ => cards::GOLD_TINT,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{BoxShadow, IntoElement as _, div};
    use verdigris_rule_engine::cards::Color;

    use crate::cards;
    use crate::views;

    use super::CardFrame;

    #[test]
    fn test_usage() {
        let frame = CardFrame {
            width: cards::CARD_REFERENCE_WIDTH,
            height: cards::CARD_REFERENCE_WIDTH / views::CARD_ASPECT,
            corner_radius: cards::CARD_REFERENCE_WIDTH * cards::FRAME_CORNER_RATIO,
            padding: cards::CARD_REFERENCE_WIDTH * cards::FRAME_PADDING_RATIO,
            rim_width: cards::CARD_REFERENCE_WIDTH * cards::RIM_WIDTH_RATIO,
            colors: vec![Color::Green],
            shadows: Vec::<BoxShadow>::new(),
            children: vec![div().into_any_element()],
        };
        assert_eq!(CardFrame::frame_tint(&frame.colors), cards::GREEN_TINT);
        assert_eq!(CardFrame::frame_tint(&[]), cards::NEUTRAL_TINT);
        assert_eq!(frame.width, cards::CARD_REFERENCE_WIDTH);
        assert_eq!(frame.children.len(), 1);
    }
}
