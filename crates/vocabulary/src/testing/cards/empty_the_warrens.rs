use crate::keywords;
use crate::prelude::*;
use crate::testing;

pub const EMPTY_THE_WARRENS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Empty the Warrens",
    definition: || {
        cards::sorcery("Empty the Warrens", cost![3, R])
            .keyword(keywords::storm())
            .spell(creates(2, testing::tokens::GOBLIN_TOKEN.definition))
    },
};
// no test_usage necessary
