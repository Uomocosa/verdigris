use crate::prelude;
use crate::testing;

pub const KNIGHT_TOKEN_WITH_VIGILANCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Knight Token",
    definition: || {
        prelude::card! {
            prelude::cards::token([prelude::WHITE]).creature(prelude::pt!(2, 2)).subtype(prelude::KNIGHT);
            prelude::vigilance(),
        }
    },
};
// no test_usage necessary
