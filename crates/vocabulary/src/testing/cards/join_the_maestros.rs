use crate::keywords;
use crate::prelude::*;
use crate::testing;

pub const JOIN_THE_MAESTROS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Join the Maestros",
    definition: || {
        cards::sorcery("Join the Maestros", cost![4, B])
            .keyword(keywords::casualty(2))
            .spell(creates(1, testing::tokens::OGRE_WARRIOR_TOKEN.definition))
    },
};
// no test_usage necessary
