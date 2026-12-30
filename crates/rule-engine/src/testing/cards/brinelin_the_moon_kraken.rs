use crate::testing::prelude::*;

pub const BRINELIN_THE_MOON_KRAKEN: Card = Card {
    name: TestCardName("Brinelin, the Moon Kraken"),
    definition: || {
        card! {
            cards::creature("Brinelin, the Moon Kraken", cost![6, U, U], pt!(6, 8))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::KRAKEN);
            partner(),
        }
    },
};
