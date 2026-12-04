use std::path::Path;

use gpui::{
    AnyElement, FontWeight, IntoElement, ObjectFit, ParentElement, Styled, StyledImage as _, div,
    img, px, rgb, rgba,
};

use crate::views;

const PT_BADGE_WIDTH: f32 = 34.0;
const PT_BADGE_HEIGHT: f32 = 20.0;
const PT_BADGE_RADIUS: f32 = 4.0;
const NAME_TEXT_SIZE: f32 = 11.0;
const PT_TEXT_SIZE: f32 = 13.0;

pub fn field_tile(
    view: &views::CardView,
    image: Option<&Path>,
    corner_radius: f32,
    tile_height: f32,
) -> AnyElement {
    let scale = tile_height / views::FIELD_TILE_HEIGHT;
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
        .child(art)
        .child(
            div()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(views::FIELD_TITLE_HEIGHT * scale))
                .bg(rgba(views::PLATE_BACKGROUND))
                .flex()
                .items_center()
                .px(px(3.0 * scale))
                .truncate()
                .font_family("Cinzel")
                .text_size(px(NAME_TEXT_SIZE * scale))
                .text_color(rgb(0x00ff_ffff))
                .child(view.card.name().to_owned()),
        )
        .children(view.card.power_toughness().map(|pt| {
            div()
                .absolute()
                .bottom(px(0.0))
                .right(px(0.0))
                .w(px(PT_BADGE_WIDTH * scale))
                .h(px(PT_BADGE_HEIGHT * scale))
                .rounded(px(PT_BADGE_RADIUS * scale))
                .bg(rgba(views::PLATE_BACKGROUND))
                .flex()
                .items_center()
                .justify_center()
                .font_weight(FontWeight::BOLD)
                .text_size(px(PT_TEXT_SIZE * scale))
                .text_color(rgb(0x00ff_ffff))
                .child(format!("{}/{}", pt.power, pt.toughness))
        }))
        .into_any_element()
}

// no test_usage necessary
