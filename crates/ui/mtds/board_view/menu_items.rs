use verdigris_server::{MoveKind, NumberedMove};

use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView, View};

pub fn menu_items(
    board: &View,
    layout: &BoardLayout,
    menu_card: Option<u64>,
    items: &[Clickable],
) -> Vec<Clickable> {
    let mut lines: Vec<Clickable> = Vec::new();
    let Some(menu) = menu_card else {
        return lines;
    };
    if let Some(card_rect) =
        items.iter().filter(|item| item.card == Some(menu)).map(|item| item.rect).max_by(|a, b| {
            (b.width * b.height)
                .partial_cmp(&(a.width * a.height))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    {
        let moves: Vec<&NumberedMove> = board
            .moves
            .iter()
            .filter(|candidate| {
                candidate.card == Some(menu)
                    && matches!(
                        candidate.kind,
                        MoveKind::Play
                            | MoveKind::Cast
                            | MoveKind::Ability
                            | MoveKind::Mana
                            | MoveKind::Attacker
                    )
            })
            .collect();
        let texts: Vec<String> = moves.iter().map(|candidate| candidate.text.clone()).collect();
        let rects = BoardView::card_menu_rects(layout, card_rect, &texts);
        for (candidate, rect) in moves.iter().zip(rects) {
            lines.push(Clickable {
                name: candidate.text.clone(),
                place: ClickPlace::List,
                card: Some(menu),
                rect,
                move_number: Some(candidate.number),
            });
        }
    }
    lines
}

// no test_usage necessary
