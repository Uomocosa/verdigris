use crate::CardFace;
use crate::battlefield;

pub fn tapped_svg(face: &CardFace) -> String {
    if !face.is_tapped {
        return String::new();
    }
    let mark = battlefield::constants::TAPPED_MARK_SIZE;
    let cx = battlefield::constants::CARD_WIDTH * battlefield::constants::TAPPED_MARK_CENTRE_X;
    let cy = battlefield::constants::CARD_HEIGHT * battlefield::constants::TAPPED_MARK_CENTRE_Y;
    let inner = mark * 28.0 / 44.0;
    let inner_x = inner.mul_add(-0.5, cx);
    let inner_y = inner.mul_add(-0.5, cy);
    let scale = inner / 24.0;
    format!(
        "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"{}\" fill-opacity=\"0.72\"/><g transform=\"translate({inner_x} {inner_y}) scale({scale})\"><path fill=\"none\" stroke=\"{}\" stroke-width=\"4\" d=\"M4 20C4 11 8 8 15 8\"/><path fill=\"{}\" d=\"M13 1l10 7-10 7z\"/></g>",
        mark * 0.5,
        battlefield::constants::TAPPED_MARK_FILL,
        battlefield::constants::BADGE_ICON_INK,
        battlefield::constants::BADGE_ICON_INK,
    )
}

// no test_usage necessary
