use crate::views;

pub fn press_up(
    press: Option<views::PressResolver>,
    entity: u64,
) -> impl Fn(&gpui::MouseUpEvent, &mut gpui::Window, &mut gpui::App) {
    move |_event: &gpui::MouseUpEvent, window: &mut gpui::Window, cx: &mut gpui::App| {
        if let Some(report) = press.as_ref() {
            report(
                &views::PressTarget {
                    card: entity,
                    down: false,
                },
                window,
                cx,
            );
        }
    }
}

// no test_usage necessary
