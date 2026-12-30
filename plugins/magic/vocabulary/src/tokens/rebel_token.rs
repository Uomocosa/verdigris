use crate::prelude;

#[must_use]
pub fn rebel_token() -> prelude::logic::CardDefinition {
    prelude::cards::token([prelude::RED]).creature(prelude::pt!(2, 2)).subtype(prelude::REBEL)
}

// no test_usage necessary
