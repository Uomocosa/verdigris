use crate::prelude::*;
pub const MONASTERY_SWIFTSPEAR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Monastery Swiftspear",
    definition: || {
        card! {
            cards::creature("Monastery Swiftspear", cost![R], pt!(1, 2))
                .subtype(HUMAN)
                .subtype(MONK);
            card_text::haste(),
            card_text::prowess(),
        }
    },
};
