use crate::prelude::*;
pub const RELIQUARY_TOWER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Reliquary Tower",
    definition: || {
        card! {
            cards::land("Reliquary Tower", []);
            card_text::tap_add(logic::ManaType::Colorless),
            card_text::you().no_maximum_hand_size(),
        }
    },
};
