use crate::prelude;
use crate::testing;

pub const FAERIE_ROGUE_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Faerie Rogue Token",
    definition: || {
        prelude::card! {
            prelude::cards::token([prelude::BLACK])
                .creature(prelude::pt!(1, 1))
                .subtype(prelude::FAERIE)
                .subtype(prelude::ROGUE);
            prelude::flying(),
        }
    },
};
// no test_usage necessary
