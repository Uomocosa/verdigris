use crate::prelude;
use crate::testing;

pub const HUMAN_WARRIOR_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Human Warrior Token",
    definition: || {
        prelude::cards::token([prelude::WHITE])
            .creature(prelude::pt!(1, 1))
            .subtype(prelude::HUMAN)
            .subtype(prelude::WARRIOR)
    },
};
// no test_usage necessary
