use vocabulary::card_text::{artifact, devour_quality};

use crate::testing::prelude::*;

pub const TEST_DEVOUR_ARTIFACT: Card = Card {
    name: TestCardName("Test Devour Artifact"),
    definition: || {
        card! {
            cards::creature("Test Devour Artifact", cost![1], pt!(1, 1));
            devour_quality(1, artifact()),
        }
    },
};
