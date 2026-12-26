use crate::prelude;

#[must_use]
pub fn hero_token() -> prelude::logic::CardDefinition {
    prelude::cards::token([]).creature(prelude::pt!(1, 1)).subtype(prelude::HERO)
}

// no test_usage necessary
