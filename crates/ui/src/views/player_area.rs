use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;
use crate::views;

#[derive(IntoElement)]
pub struct PlayerArea {
    pub player: Entity,
    pub label: String,
    pub life: i32,
    pub library_count: usize,
    pub graveyard_count: usize,
    pub battlefield: Vec<CardSnapshot>,
    pub hand: Vec<CardSnapshot>,
    pub on_card_click: Option<views::CardClickResolver>,
}

#[atomic_delegates]
impl RenderOnce for PlayerArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::EngineHost;

    use super::PlayerArea;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let snapshot = host.snapshot().players.first().expect("two players").clone();
        let view = PlayerArea {
            player: Entity::from(player),
            label: "Player 1".to_owned(),
            life: snapshot.life,
            library_count: snapshot.library.len(),
            graveyard_count: snapshot.graveyard.len(),
            battlefield: snapshot.battlefield,
            hand: snapshot.hand,
            on_card_click: None,
        };
        assert_eq!(view.label, "Player 1");
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
    }
}
