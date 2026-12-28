use crate::testing::prelude::*;

pub const TEST_PHASING_TWICE: Card = Card {
    name: TestCardName("Test Phasing Twice"),
    definition: || {
        card! {
            cards::creature("Test Phasing Twice", cost![3, U], pt!(4, 4));
            phasing(),
            phasing(),
        }
    },
};
