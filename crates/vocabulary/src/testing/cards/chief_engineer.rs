use crate::keywords;
use crate::prelude::*;

pub const CHIEF_ENGINEER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Chief Engineer",
    definition: || {
        card! {
            cards::creature("Chief Engineer", cost![1, U], pt!(1, 3))
                .subtype(terms::SubtypeId("205.3m/vedalken"))
                .subtype(ARTIFICER);
            all(spell() & card_type(ARTIFACT) & controlled_by(YOU)).gain(keywords::convoke()),
        }
    },
};
// no test_usage necessary
