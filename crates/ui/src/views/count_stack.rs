use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

#[derive(IntoElement)]
pub struct CountStack {
    pub label: String,
    pub count: usize,
}

#[atomic_delegates]
impl RenderOnce for CountStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::testing;
    use crate::testing::PreviewElement;

    use super::CountStack;

    #[test]
    fn count_stack_ui_png_preview() {
        let config = testing::preview_config(960, 540);
        let elements = vec![PreviewElement {
            label: "Library 20".to_owned(),
            build: Box::new(|_cx: &mut App| {
                testing::count_stack_for_preview("Library", 20).into_any_element()
            }),
        }];
        let scene = testing::preview_scene("count_stack", Kind::Component, elements);
        scene.run(&config).expect("count stack PNG preview");
    }

    #[test]
    fn test_usage() {
        let stack = CountStack {
            label: "Library".to_owned(),
            count: 20,
        };
        assert_eq!(stack.label, "Library");
        assert_eq!(stack.count, 20);
    }
}
