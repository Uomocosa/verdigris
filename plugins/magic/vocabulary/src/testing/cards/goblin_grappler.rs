use crate::keywords;
use crate::prelude::*;
pub const GOBLIN_GRAPPLER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Goblin Grappler",
    definition: || {
        cards::creature("Goblin Grappler", cost![R], pt!(1, 1))
            .subtype(GOBLIN)
            .keyword(keywords::provoke())
    },
};
// no test_usage necessary
