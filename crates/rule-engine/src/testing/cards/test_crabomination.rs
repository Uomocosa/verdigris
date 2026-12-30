use crate::testing::prelude::*;
use magic_vocabulary::keywords::emerge_from;

pub const TEST_CRABOMINATION: Card = Card {
    name: TestCardName("Test Crabomination"),
    definition: || {
        card! {
            cards::creature("Test Crabomination", cost![4, B, B], pt!(5, 5));
            emerge_from(artifact(), cost![5, B, B]),
        }
    },
};
