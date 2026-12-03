use crate::prelude::*;
pub const FOREST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Forest",
    definition: || {
        cards::land("Forest", [logic::LandType::Forest]).supertype(terms::Supertype::Basic)
    },
};
// no test_usage necessary
