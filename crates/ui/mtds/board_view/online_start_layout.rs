use crate::views;

const TITLE_H: f32 = 62.0;
const TITLE_H_PORTRAIT: f32 = 44.0;
const TILE_H: f32 = 62.0;
const TILE_H_PORTRAIT: f32 = 66.0;
const ROW_H: f32 = 60.0;
const EMPTY_H: f32 = 42.0;

pub fn online_start_layout(
    snapshot: &views::OnlineSnapshot,
    width: f32,
    height: f32,
) -> views::OnlineStartLayout {
    let portrait = width < 600.0;
    let (pad_x, pad_y, tile_h) = if portrait {
        (18.0, 18.0, TILE_H_PORTRAIT)
    } else {
        (24.0, 22.0, TILE_H)
    };
    let heading_height = if portrait { TITLE_H_PORTRAIT } else { TITLE_H };
    let title_gap = if portrait { 22.0 } else { 26.0 };
    let new_w = if portrait { width - 32.0 } else { 440.0 };
    let games_w = if portrait { width - 32.0 } else { 340.0 };
    let inner_w = 2.0_f32.mul_add(-pad_x, new_w);
    let tile_w = (inner_w - 10.0) / 2.0;
    let new_h = pad_y
        + 28.0
        + 16.0
        + 15.0
        + 8.0
        + tile_h
        + 18.0
        + 15.0
        + 8.0
        + tile_h
        + 22.0
        + 50.0
        + pad_y;
    let rows_h = snapshot.waiting_games.iter().fold(0.0, |total, _game| total + ROW_H).max(0.0);
    let rows_h = if snapshot.waiting_games.is_empty() {
        EMPTY_H
    } else {
        rows_h
    };
    let games_content_h = pad_y + 28.0 + 14.0 + rows_h + pad_y;
    let games_h = if portrait {
        games_content_h
    } else {
        new_h.max(games_content_h)
    };
    let total_h = if portrait {
        46.0 + heading_height + title_gap + new_h + 14.0 + games_h
    } else {
        heading_height + title_gap + new_h
    };
    let top = if portrait {
        46.0
    } else {
        ((height - total_h) / 2.0).max(8.0)
    };
    let cols_x = if portrait {
        16.0
    } else {
        ((width - 800.0) / 2.0).max(8.0)
    };
    let new_y = top + heading_height + title_gap;
    views::OnlineStartLayout {
        portrait,
        pad_x,
        pad_y,
        tile_h,
        tile_w,
        inner_w,
        new_x: cols_x,
        new_y,
        new_w,
        new_h,
        games_x: if portrait {
            16.0
        } else {
            cols_x + new_w + 20.0
        },
        games_y: if portrait {
            new_y + new_h + 14.0
        } else {
            new_y
        },
        games_w,
        games_h,
        heading_height,
        top,
        join_h: if portrait { 44.0 } else { 32.0 },
    }
}

// no test_usage necessary
