use crate::prelude::*;

pub const DRYAD_ARBOR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Dryad Arbor",
    definition: || {
        cards::land("Dryad Arbor", [logic::LandType::Forest]).creature(pt!(1, 1)).subtype(DRYAD)
    },
};
// no test_usage necessary
