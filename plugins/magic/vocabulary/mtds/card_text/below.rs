use crate::logic;
use crate::terms;

pub fn below(text: &terms::CardText) -> terms::Abilities {
    let printed = text.text.get(text.index.saturating_add(1)..);
    terms::Abilities(printed.map_or_else(Vec::new, <[logic::Ability]>::to_vec))
}

// no test_usage necessary
