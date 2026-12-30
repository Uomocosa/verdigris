use crate::keywords;
use crate::prelude::*;
pub const FLOWERFOOT_SWORDMASTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Flowerfoot Swordmaster",
    definition: || {
        cards::creature("Flowerfoot Swordmaster", cost![W], pt!(1, 2))
            .subtype(SOLDIER)
            .keyword(keywords::offspring(cost![2]))
    },
};
// no test_usage necessary
