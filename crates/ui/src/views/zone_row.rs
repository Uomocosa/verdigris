use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;

#[derive(IntoElement)]
pub struct ZoneRow {
    pub label: String,
    pub cards: Vec<CardSnapshot>,
}

#[atomic_delegates]
impl RenderOnce for ZoneRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::ZoneRow;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let cards = host.snapshot().players.first().expect("two players").hand.clone();
        let row = ZoneRow {
            label: "Hand".to_owned(),
            cards,
        };
        assert_eq!(row.label, "Hand");
        assert_eq!(row.cards.len(), 7);
    }
}
