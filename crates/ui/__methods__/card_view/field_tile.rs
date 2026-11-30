use std::path::Path;

use gpui::{
    AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage as _, div, img, px, rgb,
};

use crate::views;

pub fn field_tile(
    view: &views::CardView,
    image: Option<&Path>,
    corner_radius: f32,
    tile_height: f32,
) -> AnyElement {
    let scale = tile_height / views::FIELD_TILE_HEIGHT;
    let art_width = views::FIELD_ART_WIDTH * scale;
    let art = image.map_or_else(
        || div().size_full().rounded(px(corner_radius)).into_any_element(),
        |path| {
            img(path)
                .object_fit(ObjectFit::Cover)
                .size_full()
                .rounded(px(corner_radius))
                .into_any_element()
        },
    );
    div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .child(
            div()
                .w(px(art_width))
                .h(px(views::FIELD_TITLE_HEIGHT * scale))
                .flex()
                .items_center()
                .px(px(2.0))
                .truncate()
                .font_family("Cinzel")
                .text_size(px(12.0 * scale))
                .child(view.card.name.clone()),
        )
        .child(div().w(px(art_width)).h(px(views::FIELD_ART_HEIGHT * scale)).child(art))
        .children(view.card.power_toughness.map(|pt| {
            div()
                .absolute()
                .bottom(px(0.0))
                .right(px(0.0))
                .bg(rgb(views::CARD_BACK_TINT))
                .px(px(2.0))
                .text_xs()
                .child(format!("{}/{}", pt.power, pt.toughness))
        }))
        .into_any_element()
}

// no test_usage necessary
