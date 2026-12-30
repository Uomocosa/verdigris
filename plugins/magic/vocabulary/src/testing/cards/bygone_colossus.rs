use crate::keywords;
use crate::prelude::*;
pub const BYGONE_COLOSSUS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bygone Colossus",
    definition: || {
        cards::artifact_creature("Bygone Colossus", cost![9], pt!(9, 9))
            .keyword(keywords::warp(cost![3]))
    },
};
// no test_usage necessary
