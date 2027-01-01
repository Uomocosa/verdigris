use crate::views;

pub fn online_tile_x(layout: &views::OnlineStartLayout, index: usize) -> f32 {
    let offset = if index == 0 {
        0.0
    } else {
        layout.tile_w + 10.0
    };
    layout.new_x + layout.pad_x + offset
}

// no test_usage necessary
