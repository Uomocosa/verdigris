use crate::prelude::*;
pub const AZUSA_LOST_BUT_SEEKING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Azusa, Lost but Seeking",
    definition: || {
        card! {
            cards::creature("Azusa, Lost but Seeking", cost![2, G], pt!(1, 2))
                .supertype(terms::Supertype::Legendary)
                .subtype(HUMAN)
                .subtype(MONK);
            you().play_additional_lands(2),
        }
    },
};
// no test_usage necessary
