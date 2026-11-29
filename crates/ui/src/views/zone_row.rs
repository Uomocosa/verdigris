use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{App, IntoElement, RenderOnce, Window};
use verdigris_rule_engine::zones;

use crate::CardSnapshot;
use crate::views;

#[derive(IntoElement)]
pub struct ZoneRow {
    pub label: String,
    pub cards: Vec<CardSnapshot>,
    pub player: Entity,
    pub zone: zones::Zone,
    pub on_card_click: Option<views::CardClickResolver>,
}

#[atomic_delegates]
impl RenderOnce for ZoneRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::zones;

    use crate::EngineHost;

    use super::ZoneRow;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let cards = host.snapshot().players.first().expect("two players").hand.clone();
        let row = ZoneRow {
            label: "Hand".to_owned(),
            cards,
            player: Entity::from(player),
            zone: zones::Zone::Hand,
            on_card_click: None,
        };
        assert_eq!(row.label, "Hand");
        assert_eq!(row.cards.len(), 7);
    }
}
