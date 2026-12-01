use crate::THIS;
use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const ROGUE_KAVU: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rogue Kavu",
    definition: || {
        card! {
            cards::creature("Rogue Kavu", cost![1, R], pt!(1, 1));
            card_text::whenever(THIS.attacks_alone(), THIS.get(pt!(+2, +0))),
        }
    },
};
