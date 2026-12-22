use crate::prelude;
use crate::testing;

pub const OCTOPUS_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Octopus Token",
    definition: || {
        prelude::cards::token([prelude::BLUE])
            .creature(prelude::pt!(8, 8))
            .subtype(prelude::OCTOPUS)
    },
};
// no test_usage necessary
