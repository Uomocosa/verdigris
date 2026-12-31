use gpui::{App, IntoElement, ParentElement as _, Styled, Window, div, px};

use crate::layout;
use crate::views;

pub fn render_once_render(
    view: views::ActionBar,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let (label, handler) = view.primary_action();
    let views::ActionBar {
        can_attack,
        on_next,
        on_attack,
        scale,
        ..
    } = view;
    let design = layout::BoardLayout::from_viewport(
        layout::DESIGN_WIDTH * scale,
        layout::DESIGN_HEIGHT * scale,
    );
    let main_rect = design.main_button_rect();
    let pass_rect = design.pass_button_rect();
    let attack_rect = design.attack_button_rect();
    let relative = |rect: layout::Rect| layout::Rect {
        x: rect.x - main_rect.x,
        y: rect.y - main_rect.y,
        width: rect.width,
        height: rect.height,
    };
    div()
        .relative()
        .w(px(main_rect.width))
        .h(px(attack_rect
            .height
            .mul_add(1.0, attack_rect.y - main_rect.y)))
        .child(views::ActionBar::primary_button(
            label,
            handler,
            relative(main_rect),
            scale,
        ))
        .child(views::ActionBar::quiet_button(
            "Pass until something happens",
            on_next,
            relative(pass_rect),
            scale,
        ))
        .child(views::ActionBar::quiet_button(
            "Attack with all",
            on_attack.filter(|_| can_attack),
            relative(attack_rect),
            scale,
        ))
}

// no test_usage necessary
