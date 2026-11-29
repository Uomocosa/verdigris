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
    use super::CountStack;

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
