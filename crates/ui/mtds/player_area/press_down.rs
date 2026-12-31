use gpui::{App, Window};

use crate::views::{self, PressTarget};

pub fn press_down(
    press: Option<views::PressResolver>,
    card: u64,
) -> impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) {
    move |_event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
        if let Some(report) = press.as_ref() {
            report(&PressTarget { card, down: true }, window, cx);
        }
    }
}

// no test_usage necessary
