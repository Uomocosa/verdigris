use crate::testing::prelude::*;

pub const TEST_DOCTOR_WITH_PARTNER: Card = Card {
    name: TestCardName("Test Doctor With Partner"),
    definition: || {
        card! {
            cards::creature("Test Doctor With Partner", cost![2, U], pt!(2, 2))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::TIME_LORD)
                .subtype(magic_vocabulary::DOCTOR);
            partner(),
        }
    },
};
