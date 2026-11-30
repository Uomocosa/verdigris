use std::rc::Rc;

use gpui::{App, ClickEvent, IntoElement, ParentElement, Styled, Window, div, px};

use crate::views::{self, CardClickTarget, ClickHandler};

pub fn render_once_render(
    view: views::ZoneRow,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let cards = view.cards;
    let face = view.face;
    let tiles = if cards.is_empty() {
        div().text_xs().child("empty")
    } else {
        div().flex().flex_row().flex_wrap().justify_center().gap_2().children(
            cards.into_iter().map(|card| {
                let on_click = view.on_card_click.as_ref().map(|resolver| {
                    let resolver = Rc::clone(resolver);
                    let target = CardClickTarget {
                        card: card.clone(),
                        player: view.player,
                        zone: view.zone,
                    };
                    let handler: ClickHandler = Box::new(
                        move |_event: &ClickEvent, window: &mut Window, app: &mut App| {
                            resolver(&target, window, app);
                        },
                    );
                    handler
                });
                views::CardView {
                    card,
                    face,
                    on_click,
                }
            }),
        )
    };
    div().flex().flex_col().gap(px(4.0)).child(div().text_sm().child(view.label)).child(tiles)
}

// no test_usage necessary
