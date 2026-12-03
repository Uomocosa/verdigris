use crate::prelude::*;
pub const RELIQUARY_TOWER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Reliquary Tower",
    definition: || {
        card! {
            cards::land("Reliquary Tower", []);
            tap_add(logic::ManaType::Colorless),
            you().no_maximum_hand_size(),
        }
    },
};
// no test_usage necessary
