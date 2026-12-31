use gpui::Context;

use crate::views;

pub fn fan_hover(
    cx: &Context<views::HandFan>,
    report: Option<views::HoverResolver>,
    entity: u64,
) -> impl Fn(&bool, &mut gpui::Window, &mut gpui::App) + 'static {
    cx.listener(
        move |fan: &mut views::HandFan, hovered: &bool, window, cx| {
            fan.hovered = if *hovered {
                Some(entity)
            } else if fan.hovered == Some(entity) {
                None
            } else {
                fan.hovered
            };
            if let Some(report) = report.as_ref() {
                report(&fan.hovered, window, cx);
            }
            cx.notify();
        },
    )
}

// no test_usage necessary
