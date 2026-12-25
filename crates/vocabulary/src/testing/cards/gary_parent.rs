use crate::keywords;
use crate::prelude::*;
pub const GARY_PARENT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Parent",
    definition: || {
        cards::creature("Gary Parent", cost![W], pt!(1, 2))
            .subtype(SOLDIER)
            .keyword(keywords::offspring(cost![2]))
            .keyword(keywords::offspring(cost![3]))
    },
};
// no test_usage necessary
