use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn board_overlays(
    view: &BoardView,
    annotated: &View,
    layout: &BoardLayout,
    clickables: &[views::Clickable],
    on_stack: &views::StackResolver,
    on_move: &views::MoveResolver,
    on_damage: &views::DamageResolver,
    damage_left: Option<u32>,
) -> Vec<gpui::AnyElement> {
    let mut elements: Vec<gpui::AnyElement> = Vec::new();
    for player in &annotated.players {
        if let Some(pill) = BoardView::mana_pill(player, layout) {
            elements.push(pill);
        }
    }
    elements.extend(BoardView::blocker_lines(
        &view.view,
        layout,
        clickables,
        &view.selected_moves,
    ));
    elements.extend(BoardView::stack_overlay(&view.view, layout, on_stack));
    if let Some(pill) =
        BoardView::question_pill(&view.view, layout, view.selected_moves.len(), damage_left)
    {
        elements.push(pill);
    }
    elements.extend(BoardView::list_overlays(
        &view.view,
        layout,
        clickables,
        &view.selected_moves,
        on_move,
    ));
    elements.extend(BoardView::damage_overlay(
        &view.view,
        layout,
        clickables,
        &view.damage_amounts,
        on_damage,
    ));
    elements
}

// no test_usage necessary
