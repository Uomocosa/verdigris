use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px, rgb, rgba,
};

use crate::views::{
    DOWNLOAD_DOT_DIAMETER, DOWNLOAD_ROW_PADDING_X, DOWNLOAD_ROW_PADDING_Y, DOWNLOAD_ROW_RADIUS,
    DownloadChoice, GOLD_RIM, GOLD_SOLID, GOLD_WASH, TEXT_BORDER, TEXT_SUBDUED,
};
use crate::{constants, settings};

pub fn render_once_render(
    choice: DownloadChoice,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let DownloadChoice {
        selected,
        on_select,
    } = choice;
    let rows = [
        (
            settings::DownloadMode::AsIPlay,
            "Download as I play",
            "Fetch each card the first time you see it",
        ),
        (
            settings::DownloadMode::DecksNow,
            "Download my decks now",
            "Fetch every card in your decks before the game",
        ),
        (
            settings::DownloadMode::Never,
            "Never download",
            "Stay offline; show placeholders",
        ),
    ]
    .into_iter()
    .map(|(mode, label, sub_label)| {
        let on_select = on_select.clone();
        let is_selected = mode == selected;
        let mut row = div()
            .id(format!("download_{mode:?}"))
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded(px(DOWNLOAD_ROW_RADIUS))
            .px(px(DOWNLOAD_ROW_PADDING_X))
            .py(px(DOWNLOAD_ROW_PADDING_Y))
            .border_1()
            .border_color(if is_selected {
                rgba(GOLD_RIM)
            } else {
                rgba(TEXT_BORDER)
            })
            .hover(|style| style.border_color(rgba(GOLD_SOLID)))
            .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                on_select(&mode, window, cx);
            });
        if is_selected {
            row = row.bg(rgba(GOLD_WASH)).child(
                div()
                    .w(px(DOWNLOAD_DOT_DIAMETER))
                    .h(px(DOWNLOAD_DOT_DIAMETER))
                    .rounded(px(DOWNLOAD_DOT_DIAMETER * 0.5))
                    .bg(rgba(GOLD_SOLID))
                    .flex_shrink_0(),
            );
        } else {
            row = row.child(div().w(px(DOWNLOAD_DOT_DIAMETER)).flex_shrink_0());
        }
        row.child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(div().text_sm().text_color(rgb(constants::TEXT)).child(label))
                .child(div().text_xs().text_color(rgba(TEXT_SUBDUED)).child(sub_label)),
        )
    });
    div().flex().flex_col().gap(px(6.0)).children(rows).font_family("Inter")
}

// no test_usage necessary
