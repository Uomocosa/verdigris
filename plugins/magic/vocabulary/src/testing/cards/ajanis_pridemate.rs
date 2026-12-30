use crate::prelude::*;
pub const AJANIS_PRIDEMATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ajani's Pridemate",
    definition: || {
        card! {
            cards::creature("Ajani's Pridemate", cost![1, W], pt!(2, 2))
                .subtype(CAT)
                .subtype(SOLDIER);
            whenever(YOU.provided(GAIN_LIFE), |_| put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS)),
        }
    },
};
// no test_usage necessary
