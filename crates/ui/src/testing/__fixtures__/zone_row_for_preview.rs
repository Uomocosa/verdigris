use bevy::prelude::Entity;
use verdigris_rule_engine::zones;

use crate::CardSnapshot;
use crate::views;

#[must_use]
pub fn zone_row_for_preview(label: &str, cards: Vec<CardSnapshot>) -> views::ZoneRow {
    views::ZoneRow {
        label: label.to_owned(),
        cards,
        face: views::CardFace::Field,
        player: Entity::PLACEHOLDER,
        zone: zones::Zone::Battlefield,
        on_card_click: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::CardPreviewState;
    use crate::testing::card_snapshot_for_preview;
    use crate::testing::zone_row_for_preview;
    use crate::views;

    #[test]
    fn test_usage() {
        let card = card_snapshot_for_preview(CardPreviewState::UntappedForest);
        let row = zone_row_for_preview("Hand", vec![card]);
        assert_eq!(row.label, "Hand");
        assert_eq!(row.cards.len(), 1);
        assert_eq!(row.face, views::CardFace::Field);
    }
}
