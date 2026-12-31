use gpui::{App, Window};

use crate::views::{self, PressTarget};

pub fn press_up(
    press: Option<views::PressResolver>,
    card: u64,
) -> impl Fn(&gpui::MouseUpEvent, &mut Window, &mut App) {
    move |_event: &gpui::MouseUpEvent, window: &mut Window, cx: &mut App| {
        if let Some(report) = press.as_ref() {
            report(&PressTarget { card, down: false }, window, cx);
        }
    }
}

// no test_usage necessary
