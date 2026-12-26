use crate::prelude;

#[must_use]
pub fn octopus_token() -> prelude::logic::CardDefinition {
    prelude::cards::token([prelude::BLUE]).creature(prelude::pt!(8, 8)).subtype(prelude::OCTOPUS)
}

// no test_usage necessary
