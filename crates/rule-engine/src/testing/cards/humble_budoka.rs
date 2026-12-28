use crate::testing::prelude::*;

pub const HUMBLE_BUDOKA: Card = Card {
    name: TestCardName("Humble Budoka"),
    definition: || {
        card! {
            cards::creature("Humble Budoka", cost![1, G], pt!(2, 2));
            shroud(),
        }
    },
};
