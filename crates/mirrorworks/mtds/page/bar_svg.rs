use crate::CardFace;
use crate::full;

pub fn bar_svg(face: &CardFace, y: f32, height: f32, clip_id: &str) -> String {
    let colors = full::FrameColors::for_frame(face.frame);
    let border = full::constants::BAR_BORDER;
    let half_border = border * 0.5;
    let x = full::constants::BAR_X;
    let width = full::constants::BAR_WIDTH;
    let radius_x = full::constants::BAR_RADIUS_X;
    let radius_y = full::constants::BAR_RADIUS_Y;
    let inner_left = x + border;
    let inner_top = y + border;
    let inner_wide = border.mul_add(-2.0, width);
    let inner_tall = border.mul_add(-2.0, height);
    let stroke_left = x + half_border;
    let stroke_top = y + half_border;
    let stroke_right = x + width - half_border;
    let stroke_bottom = y + height - half_border;
    let stroke_wide = radius_x - half_border;
    let stroke_tall = radius_y - half_border;
    let bar_path = format!(
        "M{} {}H{}A{stroke_wide} {stroke_tall} 0 0 1 {stroke_right} {}V{}A{stroke_wide} {stroke_tall} 0 0 1 {} {stroke_bottom}H{}A{stroke_wide} {stroke_tall} 0 0 1 {stroke_left} {}V{}A{stroke_wide} {stroke_tall} 0 0 1 {} {stroke_top}Z",
        stroke_left + stroke_wide,
        stroke_top,
        stroke_right - stroke_wide,
        stroke_top + stroke_tall,
        stroke_bottom - stroke_tall,
        stroke_right - stroke_wide,
        stroke_left + stroke_wide,
        stroke_bottom - stroke_tall,
        stroke_top + stroke_tall,
        stroke_left + stroke_wide,
    );
    let outer_left = x - 1.5;
    let outer_top = y - 1.5;
    let outer_right = x + width + 1.5;
    let outer_bottom = y + height + 1.5;
    let outer_wide = radius_x + 1.5;
    let outer_tall = radius_y + 1.5;
    let outer_path = format!(
        "M{} {}H{}A{outer_wide} {outer_tall} 0 0 1 {outer_right} {}V{}A{outer_wide} {outer_tall} 0 0 1 {} {outer_bottom}H{}A{outer_wide} {outer_tall} 0 0 1 {outer_left} {}V{}A{outer_wide} {outer_tall} 0 0 1 {} {outer_top}Z",
        outer_left + outer_wide,
        outer_top,
        outer_right - outer_wide,
        outer_top + outer_tall,
        outer_bottom - outer_tall,
        outer_right - outer_wide,
        outer_left + outer_wide,
        outer_bottom - outer_tall,
        outer_top + outer_tall,
        outer_left + outer_wide,
    );
    let inner_wide_corner = radius_x - border;
    let inner_tall_corner = radius_y - border;
    let inner_right = inner_left + inner_wide;
    let inner_bottom = inner_top + inner_tall;
    let inner_path = format!(
        "M{} {}H{}A{inner_wide_corner} {inner_tall_corner} 0 0 1 {inner_right} {}V{}A{inner_wide_corner} {inner_tall_corner} 0 0 1 {} {inner_bottom}H{}A{inner_wide_corner} {inner_tall_corner} 0 0 1 {inner_left} {}V{}A{inner_wide_corner} {inner_tall_corner} 0 0 1 {} {inner_top}Z",
        inner_left + inner_wide_corner,
        inner_top,
        inner_right - inner_wide_corner,
        inner_top + inner_tall_corner,
        inner_bottom - inner_tall_corner,
        inner_right - inner_wide_corner,
        inner_left + inner_wide_corner,
        inner_bottom - inner_tall_corner,
        inner_top + inner_tall_corner,
        inner_left + inner_wide_corner,
    );
    let bottom6 = inner_bottom - 7.0;
    let right6 = inner_right - 6.0;
    format!(
        "<defs><linearGradient id=\"inset-top-{clip_id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#ffffff\"/><stop offset=\"1\" stop-color=\"#ffffff\" stop-opacity=\"0\"/></linearGradient><linearGradient id=\"inset-bottom-{clip_id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0\"/><stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"0.22\"/></linearGradient><linearGradient id=\"inset-left-{clip_id}\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\"><stop offset=\"0\" stop-color=\"#ffffff\" stop-opacity=\"0.6\"/><stop offset=\"1\" stop-color=\"#ffffff\" stop-opacity=\"0\"/></linearGradient><linearGradient id=\"inset-right-{clip_id}\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\"><stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0\"/><stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"0.16\"/></linearGradient><clipPath id=\"{clip_id}\"><path d=\"{inner_path}\"/></clipPath></defs><path d=\"{outer_path}\" fill=\"#0b1a12\" opacity=\"0.67\"/><path d=\"{outer_path}\" transform=\"translate(-5 6)\" fill=\"#000000\" opacity=\"0.22\"/><path d=\"{outer_path}\" transform=\"translate(-3 4)\" fill=\"#000000\" opacity=\"0.45\"/><path d=\"{bar_path}\" fill=\"url(#bar-grad)\" stroke=\"{}\" stroke-width=\"{border}\"/><g clip-path=\"url(#{clip_id})\"><rect x=\"{inner_left}\" y=\"{inner_top}\" width=\"{inner_wide}\" height=\"6\" fill=\"url(#inset-top-{clip_id})\"/><rect x=\"{inner_left}\" y=\"{bottom6}\" width=\"{inner_wide}\" height=\"7\" fill=\"url(#inset-bottom-{clip_id})\"/><rect x=\"{inner_left}\" y=\"{inner_top}\" width=\"6\" height=\"{inner_tall}\" fill=\"url(#inset-left-{clip_id})\"/><rect x=\"{right6}\" y=\"{inner_top}\" width=\"6\" height=\"{inner_tall}\" fill=\"url(#inset-right-{clip_id})\"/></g>",
        colors.line,
    )
}

// no test_usage necessary
