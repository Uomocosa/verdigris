use atomic_delegate_macros::atomic_delegates;
use gpui::{App, ClickEvent, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;

type CardClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct CardView {
    pub card: CardSnapshot,
    pub(crate) on_click: Option<CardClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for CardView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::CardView;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let card = host
            .snapshot()
            .players
            .first()
            .expect("two players")
            .hand
            .first()
            .expect("seven cards")
            .clone();
        let view = CardView {
            card,
            on_click: None,
        };
        assert_eq!(view.card.name, "Forest");
        assert!(view.card.is_land);
    }
}
