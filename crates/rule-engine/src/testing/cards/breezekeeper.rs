use crate::testing::prelude::*;

pub const BREEZEKEEPER: Card = Card {
    name: TestCardName("Breezekeeper"),
    definition: || {
        card! {
            cards::creature("Breezekeeper", cost![3, U], pt!(4, 4)).subtype(magic_vocabulary::DJINN);
            flying(),
            phasing(),
        }
    },
};
