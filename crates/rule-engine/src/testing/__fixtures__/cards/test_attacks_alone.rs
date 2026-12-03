use crate::testing::prelude::*;

pub const TEST_ATTACKS_ALONE: Card = Card {
    name: TestCardName("Test Attacks Alone"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Attacks Alone", cost![W]);
            all(creature() & controlled_by(YOU) & attacking()).counts_as(ATTACKS_ALONE),
        }
    },
};
