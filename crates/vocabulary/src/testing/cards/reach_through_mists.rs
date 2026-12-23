use crate::prelude::*;
pub const REACH_THROUGH_MISTS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Reach Through Mists",
    definition: || cards::instant("Reach Through Mists", cost![U]).subtype(ARCANE).spell(draw(1)),
};
// no test_usage necessary
