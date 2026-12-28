use crate::testing::prelude::*;

pub const YOUNG_WOLF: Card = Card {
    name: TestCardName("Young Wolf"),
    definition: || {
        card! {
            cards::creature("Young Wolf", cost![G], pt!(1, 1)).subtype(cards::WOLF);
            undying(),
        }
    },
};
