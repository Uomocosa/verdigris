use crate::keywords;
use crate::prelude::*;
pub const LEDEV_GUARDIAN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ledev Guardian",
    definition: || {
        card! {
            cards::creature("Ledev Guardian", cost![3, W], pt!(2, 4))
                .subtype(HUMAN)
                .subtype(KNIGHT);
            keywords::convoke(),
        }
    },
};
// no test_usage necessary
