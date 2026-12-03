use crate::prelude::*;
pub const SWAMP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Swamp",
    definition: || {
        cards::land("Swamp", [logic::LandType::Swamp]).supertype(terms::Supertype::Basic)
    },
};
// no test_usage necessary
