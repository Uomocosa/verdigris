use crate::prelude;

#[must_use]
pub fn warrior_token() -> prelude::logic::CardDefinition {
    prelude::cards::token([prelude::RED]).creature(prelude::pt!(1, 1)).subtype(prelude::WARRIOR)
}

// no test_usage necessary
