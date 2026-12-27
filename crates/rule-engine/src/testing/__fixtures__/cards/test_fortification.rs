use crate::testing::prelude::*;
use vocabulary::FORTIFICATION;
use vocabulary::prelude::fortify;

pub const TEST_FORTIFICATION: Card = Card {
    name: TestCardName("Test Fortification"),
    definition: || {
        card! {
            cards::CardDefinition::from_artifact("Test Fortification", cost![2]).subtype(FORTIFICATION);
            fortify(cost![3]),
        }
    },
};
