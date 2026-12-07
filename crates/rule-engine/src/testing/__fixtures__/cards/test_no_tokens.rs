use crate::testing::prelude::*;

pub const TEST_NO_TOKENS: Card = Card {
    name: TestCardName("Test No Tokens"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test No Tokens", cost![2]);
            all(controlled_by(YOU)).cant::<MoveToZone>(enter_the_battlefield()),
        }
    },
};
