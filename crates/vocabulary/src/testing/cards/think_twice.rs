use crate::keywords;
use crate::prelude::*;
pub const THINK_TWICE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Think Twice",
    definition: || {
        cards::instant("Think Twice", cost![1, U])
            .spell(draw(1))
            .keyword(keywords::flashback(cost![2, U]))
    },
};
// no test_usage necessary
