use crate::PlayerSnapshot;
use crate::views;

#[must_use]
pub fn player_area_for_preview(snapshot: &PlayerSnapshot) -> views::PlayerArea {
    views::PlayerArea {
        player: snapshot.id,
        label: "Player 1".to_owned(),
        life: snapshot.life,
        library_count: snapshot.library.len(),
        graveyard_count: snapshot.graveyard.len(),
        graveyard_top: snapshot.graveyard.last().cloned(),
        battlefield: snapshot.battlefield.clone(),
        hand: snapshot.hand.clone(),
        is_opponent: false,
        on_card_click: None,
        on_hover: None,
        tile_scale: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::PlayerAreaPreviewState;
    use crate::testing::player_area_for_preview;
    use crate::testing::player_snapshot_for_preview;

    #[test]
    fn test_usage() {
        let snapshot = player_snapshot_for_preview(PlayerAreaPreviewState::OpeningSeat);
        let view = player_area_for_preview(&snapshot);
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
        assert_eq!(view.library_count, snapshot.library.len());
        assert!(!view.is_opponent);
    }
}
