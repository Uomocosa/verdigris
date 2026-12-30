use std::fmt::Write as _;

use crate::full;
use crate::{CardFace, Pictures};

pub fn mana_svg(face: &CardFace, pictures: &Pictures) -> String {
    let size = full::constants::MANA_SYMBOL_SIZE;
    let gap = full::constants::MANA_SYMBOL_GAP;
    let step = size + gap;
    let count = f32::from(u16::try_from(face.mana_cost.len()).unwrap_or(u16::MAX));
    let first_x = step.mul_add(-count, full::constants::BAR_CONTENT_RIGHT) + gap;
    let y = (full::constants::TITLE_HEIGHT - size).mul_add(0.5, full::constants::TITLE_Y);
    let mut out = String::new();
    for (index, symbol) in face.mana_cost.iter().enumerate() {
        let index_f = f32::from(u16::try_from(index).unwrap_or(u16::MAX));
        let x = step.mul_add(index_f, first_x);
        let shadow_x = size.mul_add(0.5, x) - 1.5;
        let shadow_y = size.mul_add(0.5, y) + 3.0;
        let _ = write!(
            out,
            "<circle cx=\"{shadow_x}\" cy=\"{shadow_y}\" r=\"{}\" fill=\"#111111\"/>",
            size * 0.5
        );
        out.push_str(&pictures.symbol_markup(symbol, x, y, size));
    }
    out
}

// no test_usage necessary
