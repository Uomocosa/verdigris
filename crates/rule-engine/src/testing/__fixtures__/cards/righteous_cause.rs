use crate::testing::prelude::*;

pub const RIGHTEOUS_CAUSE: Card = Card {
    name: TestCardName("Righteous Cause"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Righteous Cause", cost![3, W, W]);
            whenever(creature().attacks(), YOU.gain_life(1)),
        }
    },
};
