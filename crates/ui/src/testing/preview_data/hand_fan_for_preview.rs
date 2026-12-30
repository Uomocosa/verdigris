use bevy::prelude::Entity;

use crate::layout;
use crate::testing;
use crate::views;

#[must_use]
pub fn hand_fan_for_preview(count: usize) -> views::HandFan {
    let forest = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
    let bears = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
    let templates = [forest, bears];
    let cards = templates
        .into_iter()
        .cycle()
        .take(count)
        .enumerate()
        .map(|(index, mut card)| {
            card.entity =
                Entity::from_bits(u64::try_from(index.saturating_add(1)).unwrap_or(u64::MAX));
            card
        })
        .collect();
    views::HandFan {
        cards,
        player: Entity::PLACEHOLDER,
        on_card_click: None,
        on_hover: None,
        hovered: None,
        entering: Vec::new(),
        hidden: Vec::new(),
        scale: 1.0,
        card_height_design: layout::HAND_CARD_HEIGHT_DESIGN,
        hover_scale: layout::HAND_HOVER_SCALE,
        hover_lift_design: layout::HAND_HOVER_LIFT_DESIGN,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::hand_fan_for_preview;

    #[test]
    fn test_usage() {
        let fan = hand_fan_for_preview(3);
        assert_eq!(fan.cards.len(), 3);
        assert_eq!(fan.cards.first().expect("a first card").name(), "Forest");
        assert_eq!(
            fan.cards.get(1).expect("a second card").name(),
            "Grizzly Bears"
        );
        assert_eq!(fan.card_height_design, 209.0);
    }
}
