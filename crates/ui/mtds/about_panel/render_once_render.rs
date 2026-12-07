use std::path::PathBuf;

use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, px, relative, rgb, rgba,
};

use crate::constants;
use crate::views::{
    ABOUT_LEGAL_LINE_HEIGHT, ABOUT_PANEL_MAX_HEIGHT, ABOUT_PANEL_PADDING_X, ABOUT_PANEL_PADDING_Y,
    ABOUT_PANEL_RADIUS, ABOUT_PANEL_WIDTH, ABOUT_SECTION_GAP, AboutPanel, CACHE_BUTTON_PADDING_X,
    CACHE_BUTTON_PADDING_Y, CACHE_BUTTON_RADIUS, DownloadChoice, GOLD_RIM, PLATE_BACKGROUND,
    TEXT_BORDER_BUTTON, TEXT_LEGAL, TEXT_SUBDUED,
};

const LEGAL_TEXT: &str = "verdigris is unofficial Fan Content permitted under the Wizards of the \
    Coast Fan Content Policy. It is not approved or endorsed by Wizards. Portions of the materials \
    used are property of Wizards of the Coast. ©Wizards of the Coast LLC.";
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const SCRYFALL_URL: &str = "https://scryfall.com";

pub fn render_once_render(
    panel: AboutPanel,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let AboutPanel {
        download,
        cache_path,
        on_download,
        on_clear_cache,
    } = panel;
    let cache_path_text = cache_path.map_or_else(
        || "Image cache: offline".to_owned(),
        |path: PathBuf| path.to_string_lossy().into_owned(),
    );
    let clear_cache = on_clear_cache.clone();
    div()
        .id("about-panel")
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
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().text_2xl().text_color(rgb(constants::WIN_TEXT)).child("verdigris"))
                .child(div().text_sm().text_color(rgba(TEXT_SUBDUED)).child(VERSION)),
        )
        .child(
            div()
                .text_xs()
                .line_height(px(ABOUT_LEGAL_LINE_HEIGHT))
                .text_color(rgba(TEXT_LEGAL))
                .child(LEGAL_TEXT),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .text_xs()
                .text_color(rgba(TEXT_LEGAL))
                .child("Card data and images courtesy of")
                .child(
                    div()
                        .id("scryfall-link")
                        .text_color(rgb(constants::CHOICE_TEXT))
                        .on_click(|_: &ClickEvent, _: &mut Window, cx: &mut App| {
                            cx.open_url(SCRYFALL_URL);
                        })
                        .child("Scryfall"),
                ),
        )
        .child(div().text_xs().text_color(rgba(TEXT_LEGAL)).child("Symbols © Wizards of the Coast"))
        .child(DownloadChoice {
            selected: download,
            on_select: on_download,
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .truncate()
                        .text_xs()
                        .text_color(rgba(TEXT_SUBDUED))
                        .child(cache_path_text),
                )
                .child(
                    div()
                        .id("clear-image-cache")
                        .text_sm()
                        .px(px(CACHE_BUTTON_PADDING_X))
                        .py(px(CACHE_BUTTON_PADDING_Y))
                        .rounded(px(CACHE_BUTTON_RADIUS))
                        .border_1()
                        .border_color(rgba(TEXT_BORDER_BUTTON))
                        .hover(|style| style.border_color(rgba(GOLD_RIM)))
                        .on_click(
                            move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                                clear_cache(event, window, cx);
                            },
                        )
                        .child("Clear image cache"),
                ),
        )
}

// no test_usage necessary
