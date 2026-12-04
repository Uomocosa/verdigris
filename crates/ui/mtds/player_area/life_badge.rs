use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use crate::views::{LIFE_BADGE_BACKGROUND, PlayerArea};

pub fn life_badge(area: &PlayerArea) -> gpui::AnyElement {
    div()
        .rounded(px(12.0))
        .bg(rgb(LIFE_BADGE_BACKGROUND))
        .px_3()
        .py_1()
        .text_sm()
        .child(format!("{} · {} life", area.label, area.life))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::life_badge;

    #[test]
    fn test_usage() {
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        life_badge(&area);
        assert_eq!(area.label, "Player 1");
    }
}
