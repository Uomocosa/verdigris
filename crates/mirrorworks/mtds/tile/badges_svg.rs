use std::fmt::Write as _;

use crate::battlefield;
use crate::{CardFace, Pictures};

pub fn badges_svg(face: &CardFace, pictures: &Pictures) -> String {
    if face.badges.is_empty() {
        return String::new();
    }
    let count = f32::from(u16::try_from(face.badges.len()).unwrap_or(u16::MAX));
    let right_limit = if face.power_toughness.is_some() {
        let plate_width = battlefield::Tile::power_toughness_width(face, pictures);
        battlefield::constants::CARD_WIDTH
            - battlefield::constants::PT_RIGHT
            - plate_width
            - battlefield::constants::BADGE_GAP
    } else {
        battlefield::constants::CARD_WIDTH - battlefield::constants::BADGE_INSET_X
    };
    let available = right_limit - battlefield::constants::BADGE_INSET_X;
    let fitted = f32::mul_add(count - 1.0, -battlefield::constants::BADGE_GAP, available) / count;
    let size = battlefield::constants::BADGE_SIZE.min(fitted).max(1.0);
    let top =
        battlefield::constants::CARD_HEIGHT - battlefield::constants::BADGE_INSET_BOTTOM - size;
    let inset = size * 2.0 / battlefield::constants::BADGE_SIZE;
    let radius = (4.0 * size / battlefield::constants::BADGE_SIZE).min(size * 0.5);
    let step = size + battlefield::constants::BADGE_GAP;
    let mut out = String::new();
    for (index, badge) in face.badges.iter().enumerate() {
        let index_f = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
        let x = f32::mul_add(index_f, step, battlefield::constants::BADGE_INSET_X);
        let _ = write!(
            out,
            "<rect x=\"{x}\" y=\"{top}\" width=\"{size}\" height=\"{size}\" rx=\"{radius}\" fill=\"{}\" fill-opacity=\"0.95\" stroke=\"{}\" stroke-width=\"1\"/>",
            battlefield::constants::BADGE_FILL,
            battlefield::constants::BADGE_BORDER
        );
        out.push_str(&battlefield::BadgeIcon::svg(
            *badge,
            x + inset,
            top + inset,
            inset.mul_add(-2.0, size),
        ));
    }
    out
}

// no test_usage necessary
