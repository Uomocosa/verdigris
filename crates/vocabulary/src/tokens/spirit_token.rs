use crate::prelude;

#[must_use]
pub fn spirit_token() -> prelude::logic::CardDefinition {
    prelude::card! {
        prelude::cards::token([prelude::WHITE, prelude::BLACK])
            .creature(prelude::pt!(1, 1))
            .subtype(prelude::SPIRIT);
        prelude::flying(),
    }
}

// no test_usage necessary
