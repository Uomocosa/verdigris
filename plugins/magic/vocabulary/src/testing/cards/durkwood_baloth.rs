use crate::keywords;
use crate::prelude::*;

pub const DURKWOOD_BALOTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Durkwood Baloth",
    definition: || {
        card! {
            cards::creature("Durkwood Baloth", cost![4, G, G], pt!(5, 5)).subtype(BEAST);
            keywords::suspend(5, cost![G]),
        }
    },
};
// no test_usage necessary
