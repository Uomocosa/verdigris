use crate::keywords;
use crate::prelude::*;
pub const GARY_CLONE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Clone",
    definition: || {
        cards::creature("Gary Clone", cost![1, W], pt!(1, 3))
            .subtype(HUMAN)
            .keyword(keywords::squad(cost![2]))
            .keyword(keywords::squad(cost![3]))
    },
};
// no test_usage necessary
