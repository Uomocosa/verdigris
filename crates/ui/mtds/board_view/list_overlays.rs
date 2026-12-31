use gpui::AnyElement;

use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn list_overlays(
    board: &View,
    layout: &BoardLayout,
    clickables: &[views::Clickable],
    selected_moves: &[u32],
    on_line: &views::MoveResolver,
) -> Vec<AnyElement> {
    let lines: Vec<&views::Clickable> = clickables
        .iter()
        .filter(|item| item.place == views::ClickPlace::List && item.move_number.is_some())
        .collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let mut elements: Vec<AnyElement> = Vec::new();
    let mut groups: Vec<Vec<&views::Clickable>> = Vec::new();
    for line in lines {
        match groups.last_mut() {
            Some(group) if BoardView::panel_contains(group, line) => group.push(line),
            _ => groups.push(vec![line]),
        }
    }
    for group in groups {
        elements.push(BoardView::list_panel(
            board,
            layout,
            &group,
            selected_moves,
            on_line,
        ));
    }
    elements
}

#[cfg(test)]
mod tests {
    use crate::views;
    use std::rc::Rc;

    use super::list_overlays;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_line: views::MoveResolver = Rc::new(|_, _, _| {});
        assert!(list_overlays(&view.view, &layout, &[], &[], &no_line).is_empty());
    }
}
