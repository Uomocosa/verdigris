use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;

#[derive(Default, IntoElement)]
pub struct PlayerArea {
    pub label: String,
    pub life: i32,
    pub library_count: usize,
    pub graveyard_count: usize,
    pub battlefield: Vec<CardSnapshot>,
    pub hand: Vec<CardSnapshot>,
}

#[atomic_delegates]
impl RenderOnce for PlayerArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::PlayerArea;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let player = host.snapshot().players.first().expect("two players").clone();
        let view = PlayerArea {
            label: "Player 1".to_owned(),
            life: player.life,
            library_count: player.library.len(),
            graveyard_count: player.graveyard.len(),
            battlefield: player.battlefield,
            hand: player.hand,
        };
        assert_eq!(view.label, "Player 1");
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
    }
}
