use crate::prelude;
use crate::testing;

pub const FISH_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Fish Token",
    definition: || {
        prelude::cards::token([prelude::BLUE])
            .creature(prelude::pt!(1, 1))
            .subtype(prelude::FISH)
            .with_enter_tapped()
    },
};
// no test_usage necessary
