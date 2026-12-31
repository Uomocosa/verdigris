use std::rc::Rc;

use gpui::{
    AnyElement, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, rgb,
    rgba,
};

use crate::constants;
use crate::layout;
use crate::views;
use crate::{BoardLayout, View};

pub fn damage_overlay(
    board: &View,
    layout: &BoardLayout,
    clickables: &[views::Clickable],
    amounts: &[(u32, u32)],
    on_adjust: &views::DamageResolver,
) -> Vec<AnyElement> {
    let mut elements: Vec<AnyElement> = Vec::new();
    let scale = layout.scale;
    for candidate in &board.moves {
        if candidate.kind != verdigris_server::MoveKind::Damage {
            continue;
        }
        let Some(stepper) = clickables
            .iter()
            .find(|item| {
                item.name.ends_with(" minus") && item.move_number == Some(candidate.number)
            })
            .map(|item| item.rect)
        else {
            continue;
        };
        let amount = amounts
            .iter()
            .find(|(number, _)| *number == candidate.number)
            .map_or(0, |(_, amount)| *amount);
        let width = layout::DAMAGE_STEPPER_WIDTH * layout.scale;
        let make_button = |label: &'static str, delta: i32, resolver: &views::DamageResolver| {
            let number = candidate.number;
            let resolver = Rc::clone(resolver);
            div()
                .id((label, number))
                .w(px(stepper.height))
                .h(px(stepper.height))
                .rounded(px(stepper.height * 0.5))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(rgb(views::QUIET_FROM), 0.0),
                    linear_color_stop(rgb(views::QUIET_TO), 1.0),
                ))
                .flex()
                .items_center()
                .justify_center()
                .font_family("Inter")
                .font_weight(FontWeight::BOLD)
                .text_size(px(17.0 * scale))
                .text_color(rgb(views::CREAM_TEXT))
                .on_click(
                    move |_event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                        resolver(&(number, delta), window, app);
                    },
                )
                .child(label)
        };
        elements.push(
            div()
                .absolute()
                .left(px(stepper.x))
                .top(px(stepper.y))
                .w(px(width))
                .h(px(stepper.height))
                .rounded(px(18.0 * scale))
                .bg(rgba(views::PANEL_BACKGROUND))
                .border(px(1.5 * scale))
                .border_color(rgba(views::SELECTED_GLOW))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(make_button("-", -1, on_adjust))
                .child(
                    div()
                        .font_family("Alegreya")
                        .font_weight(FontWeight::EXTRA_BOLD)
                        .text_size(px(22.0 * scale))
                        .text_color(rgb(views::CREAM_TEXT))
                        .child(format!("{amount}")),
                )
                .child(make_button("+", 1, on_adjust))
                .into_any_element(),
        );
        let _ = constants::BRASS;
    }
    elements
}

#[cfg(test)]
mod tests {
    use crate::views;
    use std::rc::Rc;

    use super::damage_overlay;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_adjust: views::DamageResolver = Rc::new(|_, _, _| {});
        assert!(damage_overlay(&view.view, &layout, &[], &[], &no_adjust).is_empty());
    }
}
