use crate::testing::prelude::*;
use magic_vocabulary::FORTIFICATION;
use magic_vocabulary::prelude::fortify;

pub const TEST_FORTIFICATION: Card = Card {
    name: TestCardName("Test Fortification"),
    definition: || {
        card! {
            cards::CardDefinition::from_artifact("Test Fortification", cost![2]).subtype(FORTIFICATION);
            fortify(cost![3]),
        }
    },
};
