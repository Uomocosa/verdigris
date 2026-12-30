use crate::prelude;

#[must_use]
pub fn servo_token() -> prelude::logic::CardDefinition {
    prelude::cards::token([]).artifact().creature(prelude::pt!(1, 1)).subtype(prelude::SERVO)
}

// no test_usage necessary
