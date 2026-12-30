use crate::prelude::*;
pub const MOUNTAIN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mountain",
    definition: || {
        cards::land("Mountain", [logic::LandType::Mountain]).supertype(terms::Supertype::Basic)
    },
};
// no test_usage necessary
