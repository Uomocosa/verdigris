use crate::testing::prelude::*;

pub const SICKLE_RIPPER: Card = Card {
    name: TestCardName("Sickle Ripper"),
    definition: || {
        card! {
            cards::creature("Sickle Ripper", cost![1, B], pt!(2, 1));
            wither(),
        }
    },
};
