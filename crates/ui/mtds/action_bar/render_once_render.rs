use gpui::{App, IntoElement, ParentElement as _, Styled, Window, div, px};

use crate::layout;
use crate::views;

pub fn render_once_render(
    view: views::ActionBar,
    _window: &mut Window,
    _cx: &mut App,
) -> impl IntoElement {
    let can_attack = view.can_attack;
    let has_priority = view.has_priority;
    let on_pass = view.on_pass;
    let on_next = view.on_next;
    let on_attack = view.on_attack;
    let scale = view.scale;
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
    let (label, handler) = if can_attack && on_attack.is_some() {
        ("Attack", on_attack.clone())
    } else if on_pass.is_some() {
        ("Pass", on_pass.clone())
    } else {
        ("Pass", None)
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
            has_priority,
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
