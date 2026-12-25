use crate::keywords;
use crate::prelude::*;
use crate::testing;
pub const GARY_CONSPIRATOR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Conspirator",
    definition: || {
        cards::sorcery("Gary Conspirator", cost![1, G])
            .keyword(keywords::conspire())
            .keyword(keywords::conspire())
            .spell(creates(1, testing::tokens::OGRE_WARRIOR_TOKEN.definition))
    },
};
// no test_usage necessary
