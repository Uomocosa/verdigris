use bevy::prelude::Entity;

use crate::testing;
use crate::views;

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");

#[must_use]
pub fn hand_fan_for_preview(count: usize) -> views::HandFan {
    for file in ["forest__normal.jpg", "grizzly_bears__normal.jpg"] {
        let _ = std::fs::read(format!("{CARD_ASSET_DIR}{file}"));
    }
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
        offset: 0,
        player: Entity::PLACEHOLDER,
        on_card_click: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::hand_fan_for_preview;

    #[test]
    fn test_usage() {
        let fan = hand_fan_for_preview(3);
        assert_eq!(fan.cards.len(), 3);
        assert_eq!(fan.cards.first().expect("a first card").name, "Forest");
        assert_eq!(
            fan.cards.get(1).expect("a second card").name,
            "Grizzly Bears"
        );
        assert_eq!(fan.offset, 0);
    }
}
