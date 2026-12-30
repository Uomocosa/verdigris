use crate::Pictures;
use crate::full::constants;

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
    let (view_w, view_h) = parse_view_box(header);
    if view_w <= 0.0 || view_h <= 0.0 {
        return String::new();
    }
    let scale = constants::SET_SYMBOL_HEIGHT / view_h;
    let width = view_w * scale;
    let x = constants::BAR_X + constants::BAR_WIDTH - 15.0 - width;
    let y = (constants::TYPE_HEIGHT - constants::SET_SYMBOL_HEIGHT).mul_add(0.5, constants::TYPE_Y);
    format!("<g transform=\"translate({x} {y}) scale({scale})\">{inner}</g>")
}

fn parse_view_box(header: &str) -> (f32, f32) {
    let Some(start) = header.find("viewBox") else {
        return (100.0, 100.0);
    };
    let Some(rest) = header.get(start..) else {
        return (100.0, 100.0);
    };
    let Some(quote_start) = rest.find(['"', '\'']) else {
        return (100.0, 100.0);
    };
    let Some(quote) = rest.get(quote_start..=quote_start) else {
        return (100.0, 100.0);
    };
    let Some(after) = rest.get(quote_start.saturating_add(1)..) else {
        return (100.0, 100.0);
    };
    let Some(end) = after.find(quote) else {
        return (100.0, 100.0);
    };
    let Some(values) = after.get(..end) else {
        return (100.0, 100.0);
    };
    let mut numbers = values.split_whitespace().filter_map(|part| part.parse::<f32>().ok());
    let _ = numbers.next();
    let _ = numbers.next();
    (
        numbers.next().unwrap_or(100.0),
        numbers.next().unwrap_or(100.0),
    )
}
