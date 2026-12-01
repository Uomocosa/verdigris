use crate::THIS;
use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const CHUB_TOAD: testing::ReferenceCard = testing::ReferenceCard {
    name: "Chub Toad",
    definition: || {
        card! {
            cards::creature("Chub Toad", cost![2, G], pt!(1, 1));
            card_text::whenever(THIS.blocks(), THIS.get(pt!(3, 3))),
            card_text::whenever(THIS.becomes_blocked(), THIS.get(pt!(3, 3))),
        }
    },
};
