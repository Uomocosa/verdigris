use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px, rgb};
use verdigris_rule_engine::{BATTLEFIELD, HAND};

use crate::views::{CardFace, CountStack, LIFE_BADGE_BACKGROUND, PlayerArea, ZoneRow};

pub fn render_once_render(
    view: PlayerArea,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .rounded(px(12.0))
                        .bg(rgb(LIFE_BADGE_BACKGROUND))
                        .px_3()
                        .py_1()
                        .text_sm()
                        .child(format!("{} · {} life", view.label, view.life)),
                )
                .child(CountStack {
                    label: "Library".to_owned(),
                    count: view.library_count,
                })
                .child(CountStack {
                    label: "Graveyard".to_owned(),
                    count: view.graveyard_count,
                }),
        )
        .child(ZoneRow {
            label: "Battlefield".to_owned(),
            cards: view.battlefield,
            face: CardFace::Field,
            player: view.player,
            zone: BATTLEFIELD,
            on_card_click: view.on_card_click.clone(),
        })
        .child(ZoneRow {
            label: "Hand".to_owned(),
            cards: view.hand,
            face: CardFace::Full,
            player: view.player,
            zone: HAND,
            on_card_click: view.on_card_click,
        })
}

// no test_usage necessary
