use crate::prelude::*;
pub const AJANIS_PRIDEMATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ajani's Pridemate",
    definition: || {
        card! {
            cards::creature("Ajani's Pridemate", cost![1, W], pt!(2, 2))
                .subtype(CAT)
                .subtype(SOLDIER);
            card_text::whenever(YOU.gains_life(), THIS.get(1 * PLUS_ONE_PLUS_ONE)),
        }
    },
};
