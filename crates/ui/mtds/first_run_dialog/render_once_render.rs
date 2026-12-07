use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px, relative, rgb, rgba,
};

use crate::constants;
use crate::views::{
    ABOUT_PANEL_MAX_HEIGHT, ABOUT_PANEL_PADDING_X, ABOUT_PANEL_PADDING_Y, ABOUT_PANEL_RADIUS,
    ABOUT_PANEL_WIDTH, ABOUT_SECTION_GAP, CONTINUE_BUTTON_PADDING_X, CONTINUE_BUTTON_PADDING_Y,
    CONTINUE_BUTTON_RADIUS, DownloadChoice, FirstRunDialog, GOLD_RIM, GOLD_SOLID, PLATE_BACKGROUND,
};

pub fn render_once_render(
    dialog: FirstRunDialog,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let FirstRunDialog {
        selected,
        on_select,
        on_continue,
    } = dialog;
    let continue_click = on_continue.clone();
    div()
        .id("first-run-panel")
        .w(px(ABOUT_PANEL_WIDTH))
        .max_h(relative(ABOUT_PANEL_MAX_HEIGHT))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(ABOUT_SECTION_GAP))
        .rounded(px(ABOUT_PANEL_RADIUS))
        .bg(rgba(PLATE_BACKGROUND))
        .border_1()
        .border_color(rgba(GOLD_RIM))
        .px(px(ABOUT_PANEL_PADDING_X))
        .py(px(ABOUT_PANEL_PADDING_Y))
        .font_family("Inter")
        .text_color(rgb(constants::TEXT))
        .on_click(|_: &ClickEvent, _: &mut Window, cx: &mut App| cx.stop_propagation())
        .child(div().text_2xl().text_color(rgb(constants::WIN_TEXT)).child("Card images"))
        .child(
            div()
                .text_sm()
                .child("verdigris downloads card images from Scryfall. How should it fetch them?"),
        )
        .child(DownloadChoice {
            selected,
            on_select,
        })
        .child(
            div().flex().justify_end().child(
                div()
                    .id("first-run-continue")
                    .text_sm()
                    .px(px(CONTINUE_BUTTON_PADDING_X))
                    .py(px(CONTINUE_BUTTON_PADDING_Y))
                    .rounded(px(CONTINUE_BUTTON_RADIUS))
                    .bg(rgba(GOLD_SOLID))
                    .text_color(rgba(PLATE_BACKGROUND))
                    .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                        continue_click(&selected, window, cx);
                    })
                    .child("Continue"),
            ),
        )
}

// no test_usage necessary
