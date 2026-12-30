use crate::prelude::*;

pub const MINISTRANT_OF_OBLIGATION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ministrant of Obligation",
    definition: || {
        card! {
            cards::creature("Ministrant of Obligation", cost![2, W], pt!(2, 1))
                .subtype(HUMAN)
                .subtype(CLERIC);
            afterlife(2),
        }
    },
};
// no test_usage necessary
