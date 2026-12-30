use crate::testing::prelude::*;

pub const TEST_PARTNER_WITHOUT_RECIPROCAL: Card = Card {
    name: TestCardName("Test Partner Without Reciprocal"),
    definition: || {
        card! {
            cards::creature("Test Partner Without Reciprocal", cost![2, G], pt!(2, 2))
                .supertype(cards::Supertype::Legendary)
                .subtype(magic_vocabulary::HUMAN);
            partner_with("Thalia, Guardian of Thraben"),
        }
    },
};
