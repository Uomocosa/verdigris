use crate::logic;
use crate::terms;

pub fn above(text: &terms::CardText) -> terms::Abilities {
    if text.index == usize::MAX {
        return terms::Abilities::default();
    }
    let printed = text.text.get(..text.index.min(text.text.len()));
    terms::Abilities(printed.map_or_else(Vec::new, <[logic::Ability]>::to_vec))
}

// no test_usage necessary
