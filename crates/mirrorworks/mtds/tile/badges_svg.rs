use crate::battlefield;
use std::fmt::Write as _;

use crate::CardFace;

pub fn badges_svg(face: &CardFace) -> String {
    let mut out = String::new();
    for (index, badge) in face.badges.iter().enumerate() {
        let offset = f32::from(u16::try_from(index).unwrap_or(u16::MAX)) * 21.0;
        let x = 4.0 + offset;
        let y = battlefield::constants::CARD_HEIGHT - 4.0 - battlefield::constants::BADGE_SIZE;
        let _ = write!(
            out,
            "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"{}\" fill-opacity=\"0.95\" stroke=\"{}\" stroke-width=\"1\"/>",
            battlefield::constants::BADGE_SIZE,
            battlefield::constants::BADGE_SIZE,
            battlefield::constants::BADGE_FILL,
            battlefield::constants::BADGE_BORDER
        );
        out.push_str(&battlefield::BadgeIcon::svg(
            *badge,
            x + 2.0,
            y + 2.0,
            battlefield::constants::BADGE_SIZE - 4.0,
        ));
    }
    out
}

// no test_usage necessary
