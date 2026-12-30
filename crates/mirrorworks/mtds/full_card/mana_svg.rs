use crate::full::constants;
use crate::{CardFace, Pictures};

pub fn mana_svg(face: &CardFace, pictures: &Pictures) -> String {
    let mut out = String::new();
    for (from_end, symbol) in face.mana_cost.iter().rev().enumerate() {
        let slot = f32::from(u16::try_from(from_end.saturating_add(1)).unwrap_or(u16::MAX));
        let x = constants::BAR_X + constants::BAR_WIDTH
            - 15.0
            - slot.mul_add(constants::MANA_SYMBOL_SIZE + 3.0, 0.0);
        let y = (constants::TITLE_HEIGHT - constants::MANA_SYMBOL_SIZE)
            .mul_add(0.5, constants::TITLE_Y);
        out.push_str(&pictures.symbol_markup(symbol, x, y, constants::MANA_SYMBOL_SIZE));
        let _ = &out;
    }
    out
}
