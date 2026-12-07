use crate::prelude::*;
pub const SUNHOME_STALWART: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sunhome Stalwart",
    definition: || {
        card! {
            cards::creature("Sunhome Stalwart", cost![1, W], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(SOLDIER);
            first_strike(),
            mentor(),
        }
    },
};
// no test_usage necessary
