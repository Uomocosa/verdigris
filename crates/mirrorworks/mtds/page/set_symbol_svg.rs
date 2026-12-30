use std::fmt::Write as _;

use crate::Pictures;
use crate::full;

pub fn set_symbol_svg(pictures: &Pictures) -> (String, f32) {
    let Some(set_svg) = &pictures.set_symbol_svg else {
        return (String::new(), 0.0);
    };
    let Some(open_end) = set_svg.find('>') else {
        return (String::new(), 0.0);
    };
    let Some(close_start) = set_svg.rfind("</svg") else {
        return (String::new(), 0.0);
    };
    if close_start <= open_end {
        return (String::new(), 0.0);
    }
    let header = set_svg.get(..=open_end).unwrap_or("");
    let inner = set_svg.get(open_end.saturating_add(1)..close_start).unwrap_or("");
    let (view_w, view_h) = full::Page::parse_view_box(header);
    if view_w <= 0.0 || view_h <= 0.0 {
        return (String::new(), 0.0);
    }
    let scale = (full::constants::SET_SYMBOL_MAX_WIDTH / view_w)
        .min(full::constants::SET_SYMBOL_HEIGHT / view_h);
    let width = view_w * scale;
    let height = view_h * scale;
    let x = full::constants::BAR_CONTENT_RIGHT - width;
    let y = (full::constants::TYPE_HEIGHT - height).mul_add(0.5, full::constants::TYPE_Y);
    let dilation = 1.2 / scale;
    let mut out = String::new();
    let _ = write!(
        out,
        "<defs><filter id=\"set-white\" x=\"-40%\" y=\"-40%\" width=\"180%\" height=\"180%\"><feMorphology operator=\"dilate\" radius=\"{dilation}\"/><feColorMatrix values=\"0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 1 0\"/></filter><filter id=\"set-black\"><feColorMatrix values=\"0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0\"/></filter></defs><g transform=\"translate({x} {y}) scale({scale})\"><g filter=\"url(#set-white)\">{inner}</g><g filter=\"url(#set-black)\">{inner}</g></g>"
    );
    (out, width)
}

// no test_usage necessary
