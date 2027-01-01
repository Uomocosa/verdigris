use crate::BoardView;
use crate::layout;
use crate::online;
use crate::views;

const ROW_H: f32 = 60.0;

pub fn online_start_elements(
    snapshot: &views::OnlineSnapshot,
    layout: &views::OnlineStartLayout,
) -> Vec<online::PageElement> {
    let mut elements: Vec<online::PageElement> = Vec::new();
    let formats_y = layout.new_y + layout.pad_y + 28.0 + 16.0 + 15.0 + 8.0;
    for (index, format) in snapshot.formats.iter().enumerate() {
        elements.push(BoardView::online_element(
            &format.label,
            "format",
            layout::Rect {
                x: BoardView::online_tile_x(layout, index),
                y: formats_y,
                width: layout.tile_w,
                height: layout.tile_h,
            },
            Some(u32::try_from(index).unwrap_or(u32::MAX)),
            None,
            None,
        ));
    }
    let decks_y = formats_y + layout.tile_h + 18.0 + 15.0 + 8.0;
    for (index, deck) in snapshot.decks.iter().enumerate() {
        elements.push(BoardView::online_element(
            &deck.name,
            "deck",
            layout::Rect {
                x: BoardView::online_tile_x(layout, index),
                y: decks_y,
                width: layout.tile_w,
                height: layout.tile_h,
            },
            None,
            None,
            Some(deck.name.clone()),
        ));
    }
    let create_y = decks_y + layout.tile_h + 22.0;
    elements.push(BoardView::online_element(
        "Create game",
        "create",
        layout::Rect {
            x: layout.new_x + layout.pad_x,
            y: create_y,
            width: layout.inner_w,
            height: 50.0,
        },
        None,
        None,
        None,
    ));
    let mut join_cursor = layout.games_y + layout.pad_y + 28.0 + 14.0;
    for game in &snapshot.waiting_games {
        elements.push(BoardView::online_element(
            &format!("Join {}", game.code),
            "join",
            layout::Rect {
                x: layout.games_x + layout.games_w - layout.pad_x - 64.0,
                y: join_cursor + (ROW_H - layout.join_h) / 2.0,
                width: 64.0,
                height: layout.join_h,
            },
            None,
            Some(game.code.clone()),
            None,
        ));
        join_cursor += ROW_H;
    }
    elements
}

// no test_usage necessary
