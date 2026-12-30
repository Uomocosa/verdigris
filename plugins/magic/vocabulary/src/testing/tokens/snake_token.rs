use crate::prelude;
use crate::testing;

pub const SNAKE_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Snake Token",
    definition: || {
        prelude::cards::token([prelude::GREEN]).creature(prelude::pt!(1, 1)).subtype(prelude::SNAKE)
    },
};
// no test_usage necessary
