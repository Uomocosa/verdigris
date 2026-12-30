use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::{CardFace, Pictures, Shape};

pub fn picture_key(face: &CardFace, shape: Shape, width_px: u32, pictures: &Pictures) -> u64 {
    let mut hasher = DefaultHasher::new();
    face.name.hash(&mut hasher);
    face.frame.hash(&mut hasher);
    for symbol in &face.mana_cost {
        symbol.hash(&mut hasher);
        pictures.symbol_svg(symbol).hash(&mut hasher);
    }
    face.type_line.words.hash(&mut hasher);
    face.type_line.change.hash(&mut hasher);
    for line in &face.rules_text {
        line.words.hash(&mut hasher);
        line.change.hash(&mut hasher);
    }
    face.flavor_text.hash(&mut hasher);
    face.power_toughness.hash(&mut hasher);
    face.badges.hash(&mut hasher);
    face.counters.hash(&mut hasher);
    face.is_tapped.hash(&mut hasher);
    face.credits.hash(&mut hasher);
    shape.hash(&mut hasher);
    width_px.hash(&mut hasher);
    pictures.hash_into(&mut hasher);
    hasher.finish()
}
