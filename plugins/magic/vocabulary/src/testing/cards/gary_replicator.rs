use crate::keywords;
use crate::prelude::*;
pub const GARY_REPLICATOR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Replicator",
    definition: || {
        cards::sorcery("Gary Replicator", cost![1, U])
            .keyword(keywords::replicate(cost![1, U]))
            .keyword(keywords::replicate(cost![2, U]))
            .spell(draw(1))
    },
};
// no test_usage necessary
