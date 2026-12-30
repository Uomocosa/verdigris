use crate::Pictures;
use crate::full;

pub fn set_symbol_svg(pictures: &Pictures) -> String {
    let Some(set_svg) = &pictures.set_symbol_svg else {
        return String::new();
    };
    let (Some(open_end), Some(close_start)) = (set_svg.find('>'), set_svg.rfind("</svg")) else {
        return String::new();
    };
    if close_start <= open_end {
        return String::new();
    }
    let header = set_svg.get(..=open_end).unwrap_or("");
    let inner = set_svg.get(open_end.saturating_add(1)..close_start).unwrap_or("");
    let (view_w, view_h) = full::Page::parse_view_box(header);
    if view_w <= 0.0 || view_h <= 0.0 {
        return String::new();
    }
    let scale = full::constants::SET_SYMBOL_HEIGHT / view_h;
    let width = view_w * scale;
    let x = full::constants::BAR_X + full::constants::BAR_WIDTH - 15.0 - width;
    let y = (full::constants::TYPE_HEIGHT - full::constants::SET_SYMBOL_HEIGHT)
        .mul_add(0.5, full::constants::TYPE_Y);
    format!("<g transform=\"translate({x} {y}) scale({scale})\">{inner}</g>")
}

// no test_usage necessary
