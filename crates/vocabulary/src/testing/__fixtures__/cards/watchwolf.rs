use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const WATCHWOLF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Watchwolf",
    definition: || cards::creature("Watchwolf", cost![G, W], pt!(3, 3)),
};
