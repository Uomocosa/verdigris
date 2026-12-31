use crate::PlayerView;
use crate::layout;
use crate::views;

#[must_use]
pub fn player_area_for_preview(snapshot: &PlayerView) -> views::PlayerArea {
    views::PlayerArea {
        player: snapshot.seat,
        life: snapshot.life,
        library_count: snapshot.library.len(),
        graveyard_count: snapshot.graveyard.len(),
        exile_count: snapshot.exile.len(),
        graveyard_top: snapshot.graveyard.last().cloned(),
        battlefield: snapshot.battlefield.clone(),
        hand: snapshot.hand.clone(),
        is_opponent: false,
        has_priority: false,
        hidden: Vec::new(),
        life_motion: None,
        life_elapsed_ms: 0,
        pulse_elapsed_ms: 0,
        on_card_click: None,
        on_hover: None,
        on_press: None,
        layout: layout::BoardLayout::from_viewport(1280.0, 800.0),
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::PlayerAreaPreviewState;
    use crate::testing::player_area_for_preview;
    use crate::testing::player_view_for_preview;

    #[test]
    fn test_usage() {
        let snapshot = player_view_for_preview(PlayerAreaPreviewState::OpeningSeat);
        let view = player_area_for_preview(&snapshot);
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
        assert_eq!(view.library_count, snapshot.library.len());
        assert!(!view.is_opponent);
    }
}
