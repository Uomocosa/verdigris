use crate::views;

pub fn online_waiting_layout(width: f32, height: f32) -> views::OnlineWaitingLayout {
    let portrait = width < 600.0;
    let (pad_x, pad_y) = if portrait { (18.0, 18.0) } else { (30.0, 28.0) };
    let panel_w = if portrait { width - 32.0 } else { 480.0 };
    let heading_h = if portrait { 56.0 } else { 28.0 };
    let note_h = if portrait { 40.0 } else { 20.0 };
    let back_h = if portrait { 44.0 } else { 32.0 };
    let panel_h = pad_y
        + 16.0
        + 16.0
        + heading_h
        + 8.0
        + note_h
        + 16.0
        + 40.0
        + 16.0
        + 50.0
        + 16.0
        + 18.0
        + 16.0
        + back_h
        + pad_y;
    views::OnlineWaitingLayout {
        pad_x,
        pad_y,
        panel_x: (width - panel_w) / 2.0,
        panel_y: ((height - panel_h) / 2.0).max(8.0),
        panel_w,
        panel_h,
        inner_w: 2.0_f32.mul_add(-pad_x, panel_w),
        heading_h,
        note_h,
        back_h,
        back_w: 90.0,
    }
}

// no test_usage necessary
