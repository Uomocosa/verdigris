use crate::prelude::*;
pub const SOUL_WARDEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Soul Warden",
    definition: || {
        card! {
            cards::creature("Soul Warden", cost![W], pt!(1, 1)).subtype(HUMAN);
            card_text::whenever(another_creature().enters(), YOU.gain_life(1)),
        }
    },
};
