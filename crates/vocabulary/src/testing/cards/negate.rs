use crate::prelude::*;
pub const NEGATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Negate",
    definition: || {
        cards::instant("Negate", cost![1, U]).spell(counter(target(1, noncreature_spell())))
    },
};
// no test_usage necessary
