use crate::prelude::*;
pub const ZOETIC_CAVERN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Zoetic Cavern",
    definition: || {
        card! {
            cards::land("Zoetic Cavern", []);
            tap_add(logic::ManaType::Colorless),
            morph(cost![2]),
        }
    },
};
// no test_usage necessary
