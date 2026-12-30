use crate::testing::prelude::*;
use magic_vocabulary::prelude::{BEAST, HAND, any_number_of, as_enters, in_zone, red};

pub const TEST_AMPLIFY_RED: Card = Card {
    name: TestCardName("Test Amplify Red"),
    definition: || {
        card! {
            cards::creature("Test Amplify Red", cost![1, G], pt!(2, 2)).subtype(BEAST);
            as_enters(reveal(any_number_of(
                card() & in_zone(HAND.of(YOU)) & red(),
            )))
            .then(|revealed| enters_with(revealed.count() * PLUS_ONE_PLUS_ONE)),
        }
    },
};
