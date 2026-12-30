use std::hash::Hash;

use crate::Pictures;

pub fn hash_into(pictures: &Pictures, hasher: &mut std::collections::hash_map::DefaultHasher) {
    pictures.art_jpeg.hash(hasher);
    pictures.set_symbol_svg.hash(hasher);
    pictures.mana_symbols_dir.hash(hasher);
}

// no test_usage necessary
