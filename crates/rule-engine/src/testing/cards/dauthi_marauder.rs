use crate::testing::prelude::*;

pub const DAUTHI_MARAUDER: Card = Card {
    name: TestCardName("Dauthi Marauder"),
    definition: || {
        card! {
            cards::creature("Dauthi Marauder", cost![2, B], pt!(3, 1));
            shadow(),
        }
    },
};
