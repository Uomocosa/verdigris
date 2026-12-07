use crate::testing::prelude::*;

pub const TEST_ATTACK_ALONE: Card = Card {
    name: TestCardName("Test Attack Alone"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Attack Alone", cost![W]);
            all(creature() & controlled_by(YOU) & attacking()).counts_as(ATTACK_ALONE),
        }
    },
};
