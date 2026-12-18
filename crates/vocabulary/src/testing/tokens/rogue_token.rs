use crate::prelude;
use crate::testing;

pub const ROGUE_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rogue Token",
    definition: || {
        prelude::cards::token([prelude::BLACK])
            .creature(prelude::pt!(2, 2))
            .subtype(prelude::ROGUE)
            .with_enter_tapped()
    },
};
// no test_usage necessary
