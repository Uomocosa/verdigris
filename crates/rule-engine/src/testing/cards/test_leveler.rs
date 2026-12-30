use crate::testing::prelude::*;
use magic_vocabulary::prelude::level_up;

pub const TEST_LEVELER: Card = Card {
    name: TestCardName("Test Leveler"),
    definition: || {
        card! {
            cards::creature("Test Leveler", cost![2], pt!(2, 2));
            level_up(cost![1]),
        }
    },
};
