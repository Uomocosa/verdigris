use crate::keywords;
use crate::prelude::*;
use crate::testing;
pub const GARY_MAESTRO: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Maestro",
    definition: || {
        cards::sorcery("Gary Maestro", cost![4, B])
            .keyword(keywords::casualty(2))
            .keyword(keywords::casualty(2))
            .spell(creates(1, testing::tokens::OGRE_WARRIOR_TOKEN.definition))
    },
};
// no test_usage necessary
