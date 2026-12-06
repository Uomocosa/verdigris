use crate::prelude;
use crate::testing;

pub const SOLDIER_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Soldier Token",
    definition: || {
        prelude::cards::token([prelude::WHITE])
            .creature(prelude::pt!(1, 1))
            .subtype(prelude::SOLDIER)
    },
};
// no test_usage necessary
