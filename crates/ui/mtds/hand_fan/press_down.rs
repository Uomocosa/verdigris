use crate::views;

pub fn press_down(
    press: Option<views::PressResolver>,
    entity: u64,
) -> impl Fn(&gpui::MouseDownEvent, &mut gpui::Window, &mut gpui::App) {
    move |_event: &gpui::MouseDownEvent, window: &mut gpui::Window, cx: &mut gpui::App| {
        if let Some(report) = press.as_ref() {
            report(
                &views::PressTarget {
                    card: entity,
                    down: true,
                },
                window,
                cx,
            );
        }
    }
}

// no test_usage necessary
