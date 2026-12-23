use crate::keywords;
use crate::prelude::*;

pub const TEVAL_ARBITER_OF_VIRTUE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Teval, Arbiter of Virtue",
    definition: || {
        card! {
            cards::creature("Teval, Arbiter of Virtue", cost![2, B, G, U], pt!(6, 6))
                .supertype(terms::Supertype::Legendary)
                .subtype(SPIRIT)
                .subtype(terms::SubtypeId("205.3m/dragon"));
            keywords::flying(),
            keywords::lifelink(),
            all(spell() & controlled_by(YOU)).gain(keywords::delve()),
        }
    },
};
// no test_usage necessary
