use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::views::{AVATAR_SIZE, PlayerArea};

pub fn opponent_seat(area: &PlayerArea) -> AnyElement {
    div()
        .relative()
        .child(area.avatar())
        .child(
            div()
                .absolute()
                .left(px(AVATAR_SIZE + 6.0))
                .top(px(-24.0))
                .child(area.hidden_hand_strip()),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use crate::testing::PlayerAreaPreviewState;

    use super::opponent_seat;

    #[test]
    fn test_usage() {
        let snapshot = testing::player_snapshot_for_preview(PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        opponent_seat(&area);
        assert_eq!(area.hand.len(), 7);
    }
}
