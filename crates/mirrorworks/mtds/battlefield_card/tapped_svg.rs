use crate::CardFace;
use crate::battlefield::constants;

pub fn tapped_svg(face: &CardFace) -> String {
    if face.is_tapped {
        let mark = constants::TAPPED_MARK_SIZE;
        let cx = constants::CARD_WIDTH * 0.5;
        let cy = constants::CARD_HEIGHT * 0.54;
        format!(
            "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"7\" fill=\"#808080\" opacity=\"0.35\" clip-path=\"url(#card-clip)\"/><circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"{}\" opacity=\"0.72\"/><path d=\"M{} {} A{} {} 0 1 1 {} {}\" fill=\"none\" stroke=\"#f3ead0\" stroke-width=\"4\"/><path d=\"M{} {}l10 7-10 7z\" fill=\"#f3ead0\"/>",
            constants::CARD_WIDTH,
            constants::CARD_HEIGHT,
            mark * 0.5,
            constants::TAPPED_MARK_FILL,
            cx - 12.0,
            cy + 11.0,
            12.0,
            12.0,
            cx + 3.0,
            cy - 11.0,
            cx + 3.0,
            cy - 18.0
        )
    } else {
        String::new()
    }
}
