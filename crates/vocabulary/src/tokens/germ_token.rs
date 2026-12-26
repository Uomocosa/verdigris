use crate::prelude;

#[must_use]
pub fn germ_token() -> prelude::logic::CardDefinition {
    prelude::cards::token([prelude::BLACK])
        .creature(prelude::pt!(0, 0))
        .subtype(prelude::PHYREXIAN)
        .subtype(prelude::GERM)
}

// no test_usage necessary
