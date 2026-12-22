use crate::keywords;
use crate::prelude::*;

pub const ANCESTRAL_VISION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ancestral Vision",
    definition: || {
        card! {
            cards::sorcery("Ancestral Vision", cost![U]);
            keywords::suspend(4, cost![U]),
            target(1, player()).draw(3),
        }
    },
};
// no test_usage necessary
