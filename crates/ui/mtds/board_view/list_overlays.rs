use std::rc::Rc;

use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::constants;
use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn list_overlays(
    board: &View,
    layout: &BoardLayout,
    clickables: &[views::Clickable],
    selected_moves: &[u32],
    on_line: &views::MoveResolver,
) -> Vec<AnyElement> {
    let _ = board;
    let scale = layout.scale;
    let lines: Vec<&views::Clickable> = clickables
        .iter()
        .filter(|item| item.place == views::ClickPlace::List && item.move_number.is_some())
        .collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let mut elements: Vec<AnyElement> = Vec::new();
    let mut groups: Vec<Vec<&views::Clickable>> = Vec::new();
    for line in lines {
        match groups.last_mut() {
            Some(group) if BoardView::panel_contains(group, line) => group.push(line),
            _ => groups.push(vec![line]),
        }
    }
    for group in groups {
        let Some(first) = group.first() else {
            continue;
        };
        let Some(last) = group.last() else {
            continue;
        };
        let panel_y = 14.0f32.mul_add(-scale, first.rect.y).max(4.0);
        let panel_height = 14.0f32.mul_add(scale, last.rect.y + last.rect.height - panel_y);
        let mut panel = div()
            .absolute()
            .left(px(14.0f32.mul_add(-scale, first.rect.x)))
            .top(px(panel_y))
            .w(px(28.0f32.mul_add(scale, first.rect.width)))
            .h(px(panel_height))
            .rounded(px(14.0 * scale))
            .bg(rgb(0x1418_1cf2))
            .border(px(1.5 * scale))
            .border_color(rgb(0xc9a2_4a99))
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
        for line in &group {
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
                    .h(px(BoardView::list_line_height(layout)))
                    .rounded(px(8.0 * scale))
                    .bg(rgb(if is_selected {
                        0xc9a2_4a1f
                    } else {
                        0x0b0d_1033
                    }))
                    .border(px(if is_selected { 1.5 } else { 1.0 } * scale))
                    .border_color(rgb(if is_selected {
                        constants::BRASS
                    } else {
                        0xe0e0_e026
                    }))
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
        elements.push(panel.into_any_element());
    }
    elements
}

#[cfg(test)]
mod tests {
    use crate::views;
    use std::rc::Rc;

    use super::list_overlays;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_line: views::MoveResolver = Rc::new(|_, _, _| {});
        assert!(list_overlays(&view.view, &layout, &[], &[], &no_line).is_empty());
    }
}
