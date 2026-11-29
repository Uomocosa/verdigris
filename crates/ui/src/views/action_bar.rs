use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::views;

#[derive(IntoElement)]
pub struct ActionBar {
    pub can_attack: bool,
    pub on_pass: Option<views::ClickHandler>,
    pub on_next: Option<views::ClickHandler>,
    pub on_attack: Option<views::ClickHandler>,
    pub on_new_game: Option<views::ClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for ActionBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use super::ActionBar;

    #[test]
    fn test_usage() {
        let bar = ActionBar {
            can_attack: false,
            on_pass: None,
            on_next: None,
            on_attack: None,
            on_new_game: None,
        };
        assert!(!bar.can_attack);
        assert!(bar.on_pass.is_none());
        assert!(bar.on_next.is_none());
        assert!(bar.on_attack.is_none());
        assert!(bar.on_new_game.is_none());
    }
}
