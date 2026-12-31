use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use crate::layout;
use crate::views::{self, CountStack, PlayerArea};

pub fn piles(area: &PlayerArea) -> gpui::AnyElement {
    let pile_pad = |count: usize, scale: f32| {
        let layers = if count <= 1 {
            0
        } else if count <= 5 {
            2
        } else if count <= 15 {
            3
        } else {
            layout::PILE_LAYERS_LARGE
        };
        layout::PILE_LAYER_OFFSET * scale * f32::from(u16::try_from(layers).unwrap_or(u16::MAX))
    };
    let scale = area.layout.scale;
    let library = CountStack {
        label: "Library".to_owned(),
        count: area.library_count,
        top: None,
        card_height: area.layout.pile_height,
        on_hover: None,
        hidden_top: false,
    };
    let graveyard_hidden =
        area.graveyard_top.as_ref().is_some_and(|top| area.hidden.contains(&top.id));
    let graveyard = CountStack {
        label: "Graveyard".to_owned(),
        count: area.graveyard_count,
        top: area.graveyard_top.clone(),
        card_height: area.layout.pile_height,
        on_hover: area.on_hover.clone(),
        hidden_top: graveyard_hidden,
    };
    let width = (layout::PILE_SPACING + layout::PILE_CARD_WIDTH)
        .mul_add(area.layout.scale, pile_pad(area.graveyard_count, scale));
    let height =
        area.layout.pile_height + pile_pad(area.library_count.max(area.graveyard_count), scale);
    let mut root = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .child(div().absolute().left(px(0.0)).top(px(0.0)).child(library))
        .child(
            div()
                .absolute()
                .left(px(layout::PILE_SPACING * area.layout.scale))
                .top(px(0.0))
                .child(graveyard),
        );
    if area.exile_count > 0 {
        root = root.child(
            div()
                .absolute()
                .left(px(layout::PILE_SPACING * area.layout.scale))
                .top(px(4.0f32.mul_add(scale, height)))
                .font_family("Inter")
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_size(px(11.0 * scale))
                .text_color(rgb(views::CREAM_TEXT))
                .child(format!("Exile {}", area.exile_count)),
        );
    }
    root.into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::piles;

    #[test]
    fn test_usage() {
        let snapshot =
            testing::player_view_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        piles(&area);
        assert_eq!(area.library_count, snapshot.library.len());
        assert!(area.graveyard_top.is_none());
    }
}
