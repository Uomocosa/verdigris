use crate::prelude::*;
pub const ESSENCE_SCATTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Essence Scatter",
    definition: || {
        cards::instant("Essence Scatter", cost![1, U]).spell(counter(target(1, spell() & CREATURE)))
    },
};
// no test_usage necessary
