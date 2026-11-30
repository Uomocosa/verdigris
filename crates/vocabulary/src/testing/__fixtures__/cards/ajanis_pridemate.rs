use crate::PLUS_ONE_PLUS_ONE;
use crate::THIS;
use crate::YOU;
use crate::abilities;
use crate::card;
use crate::cards;
use crate::cost;
use crate::pt;
use crate::testing;

pub const AJANIS_PRIDEMATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ajani's Pridemate",
    definition: || {
        card! {
            cards::creature("Ajani's Pridemate", cost![1, W], pt!(2, 2))
                .subtype(cards::CAT)
                .subtype(cards::SOLDIER);
            abilities::whenever(YOU.gains_life(), THIS.get(1 * PLUS_ONE_PLUS_ONE)),
        }
    },
};
