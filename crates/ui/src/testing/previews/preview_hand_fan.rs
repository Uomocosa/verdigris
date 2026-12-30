use std::cell::Cell;

use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
    Window, div, rgb,
};

use crate::constants;
use crate::testing;
use crate::views;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

const BACKDROP: u32 = 0x001e_1e1e;

pub struct PreviewHandFan;

impl Render for PreviewHandFan {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fan = window.use_keyed_state("preview-hand-fan", cx, |_, _| {
            testing::hand_fan_for_preview(Self::count())
        });
        fan.update(cx, |fan: &mut views::HandFan, _| {
            let count = Self::count();
            if fan.cards.len() != count {
                fan.retarget(testing::hand_fan_for_preview(count).cards);
            }
        });
        div()
            .size_full()
            .bg(rgb(BACKDROP))
            .text_color(rgb(constants::TEXT))
            .font_family("Inter")
            .child(lele_gpui_preview::scene::GpuiScene::centered(
                fan.into_any_element(),
                window,
            ))
            .into_any_element()
    }
}

impl PreviewHandFan {
    pub fn apply_draw(window: &mut Window, _cx: &mut App) {
        COUNT.with(|stored| stored.set(7));
        window.refresh();
    }

    pub fn root_build(_window: &mut Window, cx: &mut App) -> AnyView {
        views::Fonts::register(cx);
        cx.new(|_| Self).into()
    }
}

#[rustfmt::skip]
impl PreviewHandFan {
    pub fn reset_draw() { COUNT.with(|stored| stored.set(6)); }
    pub fn reset_hover() { COUNT.with(|stored| stored.set(7)); }
    pub fn count() -> usize { COUNT.with(Cell::get) }
    pub fn rest(window: &mut Window, _cx: &mut App) { window.refresh(); }
}

#[cfg(test)]
mod tests {
    use super::PreviewHandFan;

    #[test]
    fn test_usage() {
        PreviewHandFan::reset_draw();
        assert_eq!(PreviewHandFan::count(), 6);
        PreviewHandFan::reset_hover();
        assert_eq!(PreviewHandFan::count(), 7);
    }
}
