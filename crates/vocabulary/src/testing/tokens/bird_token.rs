use crate::prelude;
use crate::testing;

pub const BIRD_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bird Token",
    definition: || {
        prelude::card! {
            prelude::cards::token([prelude::WHITE]).creature(prelude::pt!(1, 1)).subtype(prelude::BIRD);
            prelude::flying(),
        }
    },
};
// no test_usage necessary
