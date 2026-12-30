use crate::testing::prelude::*;

pub const THE_THIRD_DOCTOR: Card = Card {
    name: TestCardName("The Third Doctor"),
    definition: || {
        card! {
            cards::creature("The Third Doctor", cost![2, G, U], pt!(2, 2))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::TIME_LORD)
                .subtype(magic_vocabulary::DOCTOR);
            trample(),
        }
    },
};
