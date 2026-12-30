use crate::full;
use crate::{CardFace, Pictures};

pub fn mana_svg(face: &CardFace, pictures: &Pictures) -> String {
    let mut out = String::new();
    for (from_end, symbol) in face.mana_cost.iter().rev().enumerate() {
        let slot = f32::from(u16::try_from(from_end.saturating_add(1)).unwrap_or(u16::MAX));
        let x = full::constants::BAR_X + full::constants::BAR_WIDTH
            - 15.0
            - slot.mul_add(full::constants::MANA_SYMBOL_SIZE + 3.0, 0.0);
        let y = (full::constants::TITLE_HEIGHT - full::constants::MANA_SYMBOL_SIZE)
            .mul_add(0.5, full::constants::TITLE_Y);
        out.push_str(&pictures.symbol_markup(symbol, x, y, full::constants::MANA_SYMBOL_SIZE));
        let _ = &out;
    }
    out
}

// no test_usage necessary
