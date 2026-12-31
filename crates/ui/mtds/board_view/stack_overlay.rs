use gpui::AnyElement;

use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn stack_overlay(
    board: &View,
    layout: &BoardLayout,
    on_stack_click: &views::StackResolver,
) -> Vec<AnyElement> {
    if board.stack.is_empty() {
        return Vec::new();
    }
    let first = BoardView::stack_item_rect(layout, 0);
    let mut elements: Vec<AnyElement> = Vec::new();
    elements.push(BoardView::stack_label(layout, first));
    for (index, item) in board.stack.iter().rev().enumerate() {
        let _rect = BoardView::stack_item_rect(layout, index);
        elements.push(BoardView::stack_item_element(
            board,
            layout,
            item,
            index,
            on_stack_click,
        ));
    }
    elements
}

#[cfg(test)]
mod tests {
    use crate::views;
    use std::rc::Rc;

    use super::stack_overlay;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_stack: views::StackResolver = Rc::new(|_, _, _| {});
        let elements = stack_overlay(&view.view, &layout, &no_stack);
        assert!(elements.is_empty(), "an empty stack draws nothing");
    }
}
