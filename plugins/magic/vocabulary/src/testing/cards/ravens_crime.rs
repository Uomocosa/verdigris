use crate::keywords;
use crate::prelude::*;
pub const RAVENS_CRIME: testing::ReferenceCard = testing::ReferenceCard {
    name: "Raven's Crime",
    definition: || {
        cards::sorcery("Raven's Crime", cost![B])
            .spell(target(1, PLAYER).discard(1))
            .keyword(keywords::retrace())
    },
};
// no test_usage necessary
