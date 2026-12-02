use gpui::{IntoElement, ParentElement, Styled, div};

use crate::views::{CountStack, PlayerArea};

pub fn piles(area: &PlayerArea, pile_height: f32) -> gpui::AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .child(CountStack {
            label: "Library".to_owned(),
            count: area.library_count,
            top: None,
            card_height: pile_height,
            on_hover: None,
        })
        .child(CountStack {
            label: "Graveyard".to_owned(),
            count: area.graveyard_count,
            top: area.graveyard_top.clone(),
            card_height: pile_height,
            on_hover: area.on_hover.clone(),
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;

    use super::piles;

    #[test]
    fn test_usage() {
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        piles(&area, layout.pile_height);
        assert_eq!(area.library_count, snapshot.library.len());
        assert!(area.graveyard_top.is_none());
    }
}
