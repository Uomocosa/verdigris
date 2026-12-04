use crate::prelude::*;
pub const AJANIS_PRIDEMATE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ajani's Pridemate",
    definition: || {
        card! {
            cards::creature("Ajani's Pridemate", cost![1, W], pt!(2, 2))
                .subtype(CAT)
                .subtype(SOLDIER);
            whenever(YOU.provided(GAINS_LIFE), |_| THIS.get(1 * PLUS_ONE_PLUS_ONE)),
        }
    },
};
// no test_usage necessary
