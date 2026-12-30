use crate::prelude;
use crate::testing;

pub const RABBIT_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rabbit Token",
    definition: || {
        prelude::cards::token([prelude::WHITE])
            .creature(prelude::pt!(1, 1))
            .subtype(prelude::RABBIT)
    },
};
// no test_usage necessary
