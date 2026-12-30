use crate::prelude;

#[must_use]
pub fn fish_token() -> prelude::logic::CardDefinition {
    prelude::cards::token([prelude::BLUE]).creature(prelude::pt!(1, 1)).subtype(prelude::FISH)
}

// no test_usage necessary
