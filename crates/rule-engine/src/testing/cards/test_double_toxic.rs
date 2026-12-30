use crate::testing::prelude::*;
use magic_vocabulary::prelude::toxic;

pub const TEST_DOUBLE_TOXIC: Card = Card {
    name: TestCardName("Test Double Toxic"),
    definition: || {
        card! {
            cards::creature("Test Double Toxic", cost![1, B], pt!(1, 1));
            toxic(1),
            toxic(1),
        }
    },
};
