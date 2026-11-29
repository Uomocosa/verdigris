use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, rgb};

pub struct BoardView;

impl Render for BoardView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.title();
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x001e_1e1e))
            .text_color(rgb(0x00ff_ffff))
            .text_2xl()
            .child(title)
    }
}

#[rustfmt::skip]
impl BoardView {
    #[must_use]
    pub const fn title(&self) -> &'static str { "verdigris" }
}

#[cfg(test)]
mod tests {
    use super::BoardView;

    #[test]
    fn test_usage() {
        let view = BoardView;
        assert_eq!(view.title(), "verdigris");
    }
}
