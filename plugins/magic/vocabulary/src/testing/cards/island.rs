use crate::prelude::*;
pub const ISLAND: testing::ReferenceCard = testing::ReferenceCard {
    name: "Island",
    definition: || {
        cards::land("Island", [logic::LandType::Island]).supertype(terms::Supertype::Basic)
    },
};
// no test_usage necessary
