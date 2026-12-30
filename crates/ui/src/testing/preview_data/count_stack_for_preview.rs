use crate::layout;
use crate::views;

#[must_use]
pub fn count_stack_for_preview(label: &str, count: usize) -> views::CountStack {
    views::CountStack {
        label: label.to_owned(),
        count,
        top: None,
        card_height: layout::HAND_CARD_HEIGHT_DESIGN,
        on_hover: None,
        hidden_top: false,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::count_stack_for_preview;

    #[test]
    fn test_usage() {
        let stack = count_stack_for_preview("Library", 20);
        assert_eq!(stack.label, "Library");
        assert_eq!(stack.count, 20);
    }
}
