use crate::keywords;
use crate::prelude::*;
pub const RADICAL_IDEA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Radical Idea",
    definition: || {
        cards::instant("Radical Idea", cost![1, U])
            .spell(draw(1))
            .keyword(keywords::jump_start(cost![1, U]))
    },
};
// no test_usage necessary
