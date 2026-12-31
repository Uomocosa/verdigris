use std::rc::Rc;

use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb, rgba,
};

use crate::constants;
use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn list_panel(
    board: &View,
    layout: &BoardLayout,
    group: &[&views::Clickable],
    selected_moves: &[u32],
    on_line: &views::MoveResolver,
) -> AnyElement {
    let scale = layout.scale;
    let (Some(first), Some(last)) = (group.first(), group.last()) else {
        return div().into_any_element();
    };
    let title = BoardView::list_title(board, first);
    let title_space = if title.is_some() { 26.0 * scale } else { 0.0 };
    let panel_y = (14.0f32.mul_add(-scale, first.rect.y) - title_space).max(4.0);
    let panel_height = 14.0f32.mul_add(scale, last.rect.y + last.rect.height - panel_y);
    let panel = div()
        .absolute()
        .left(px(14.0f32.mul_add(-scale, first.rect.x)))
        .top(px(panel_y))
        .w(px(28.0f32.mul_add(scale, first.rect.width)))
        .h(px(panel_height))
        .rounded(px(14.0 * scale))
        .bg(rgba(views::PANEL_BACKGROUND))
        .border(px(1.5 * scale))
        .border_color(rgba(views::GOLD_RIM))
        .shadow(vec![
            gpui::BoxShadow::new(
                px(0.0),
                px(12.0 * scale),
                gpui::rgba(views::CARD_SHADOW).into(),
            )
            .blur_radius(px(40.0 * scale)),
        ])
        .p(px(14.0 * scale))
        .flex()
        .flex_col()
        .gap(px(7.0 * scale));
    let mut panel = match title {
        Some(title) => panel.child(
            div()
                .font_family("Alegreya")
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(19.0 * scale))
                .text_color(rgb(views::CREAM_TEXT))
                .child(title),
        ),
        None => panel,
    };
    for line in group.iter().copied() {
        let Some(number) = line.move_number else {
            continue;
        };
        let resolver = Rc::clone(on_line);
        let handler: views::ClickHandler = Rc::new(
            move |_event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                resolver(&number, window, app);
            },
        );
        let is_selected = selected_moves.contains(&number);
        panel = panel.child(
            div()
                .id(("list-line", number))
                .w_full()
                .min_h(px(BoardView::list_line_height(layout)))
                .rounded(px(8.0 * scale))
                .bg(rgba(if is_selected {
                    views::GOLD_WASH
                } else {
                    views::LIST_LINE_BACKGROUND
                }))
                .border(px(if is_selected { 1.5 } else { 1.0 } * scale))
                .border_color(if is_selected {
                    rgb(constants::BRASS)
                } else {
                    rgba(views::TEXT_BORDER)
                })
                .px(px(12.0 * scale))
                .flex()
                .items_center()
                .font_family("Inter")
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(14.0 * scale))
                .text_color(rgb(views::CREAM_TEXT))
                .on_click(
                    move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                        handler(event, window, app);
                    },
                )
                .child(line.name.clone()),
        );
    }
    panel.into_any_element()
}

// no test_usage necessary
