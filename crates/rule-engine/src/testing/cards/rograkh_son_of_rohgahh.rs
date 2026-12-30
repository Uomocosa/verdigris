use crate::testing::prelude::*;

pub const ROGRAKH_SON_OF_ROHGAHH: Card = Card {
    name: TestCardName("Rograkh, Son of Rohgahh"),
    definition: || {
        card! {
            cards::creature("Rograkh, Son of Rohgahh", cost![0], pt!(0, 1))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::KOBOLD)
                .subtype(magic_vocabulary::WARRIOR);
            first_strike(),
            menace(),
            trample(),
            partner(),
        }
    },
};
