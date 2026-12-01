use crate::card;
use crate::card_text;
use crate::cards;
use crate::testing;

pub const RELIQUARY_TOWER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Reliquary Tower",
    definition: || {
        card! {
            cards::land("Reliquary Tower", []);
            card_text::tap_add(cards::ManaType::Colorless),
            card_text::you().no_maximum_hand_size(),
        }
    },
};
