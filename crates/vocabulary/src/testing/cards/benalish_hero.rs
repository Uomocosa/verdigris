use crate::prelude::*;
pub const BENALISH_HERO: testing::ReferenceCard = testing::ReferenceCard {
    name: "Benalish Hero",
    definition: || {
        card! {
            cards::creature("Benalish Hero", cost![W], pt!(1, 1))
                .subtype(HUMAN)
                .subtype(SOLDIER);
            banding(),
        }
    },
};
// no test_usage necessary
