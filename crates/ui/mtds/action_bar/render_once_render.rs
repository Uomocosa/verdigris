use gpui::{
    App, BoxShadow, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, rgb,
    rgba,
};

use crate::views::{
    ACTIONABLE_GLOW, ActionBar, CARD_SHADOW, ClickHandler, MUTED_TEXT, PRIMARY_FROM,
    PRIMARY_GLOW_BLUR, PRIMARY_GLOW_SPREAD, PRIMARY_HEIGHT, PRIMARY_TO, PRIMARY_WIDTH,
};

pub fn render_once_render(
    view: ActionBar,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let ActionBar {
        can_attack,
        has_priority,
        on_pass,
        on_next,
        on_attack,
        on_new_game,
    } = view;
    let text_button = |label: &'static str, handler: Option<ClickHandler>| {
        let element = div().text_sm().text_color(rgb(MUTED_TEXT)).child(label).id(label);
        if let Some(handler) = handler {
            element.on_click(
                move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                    handler(event, window, app);
                },
            )
        } else {
            element.opacity(0.35)
        }
    };
    let (label, handler) = if can_attack && on_attack.is_some() {
        ("Attack", on_attack.clone())
    } else if on_pass.is_some() {
        ("Pass", on_pass)
    } else if on_new_game.is_some() {
        ("Next game", on_new_game.clone())
    } else {
        ("Pass", None)
    };
    let mut shadow =
        vec![BoxShadow::new(px(0.0), px(6.0), rgba(CARD_SHADOW).into()).blur_radius(px(14.0))];
    if has_priority {
        shadow.insert(
            0,
            BoxShadow::new(px(0.0), px(0.0), rgba(ACTIONABLE_GLOW).into())
                .blur_radius(px(PRIMARY_GLOW_BLUR))
                .spread_radius(px(PRIMARY_GLOW_SPREAD)),
        );
    }
    let primary = div()
        .w(px(PRIMARY_WIDTH))
        .h(px(PRIMARY_HEIGHT))
        .rounded(px(PRIMARY_HEIGHT * 0.5))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(rgb(PRIMARY_FROM), 0.0),
            linear_color_stop(rgb(PRIMARY_TO), 1.0),
        ))
        .shadow(shadow)
        .flex()
        .items_center()
        .justify_center()
        .text_color(rgb(0x00ff_ffff))
        .text_xl()
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
        .id("primary-action");
    let primary = if let Some(handler) = handler {
        primary
            .on_click(
                move |event: &ClickEvent, window: &mut Window, app: &mut App| {
                    handler(event, window, app);
                },
            )
            .into_any_element()
    } else {
        primary.into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(4.0))
        .child(text_button("Pass until something happens", on_next))
        .child(text_button(
            "Attack with all",
            on_attack.filter(|_| can_attack),
        ))
        .child(text_button("New game", on_new_game))
        .child(primary)
}

// no test_usage necessary
