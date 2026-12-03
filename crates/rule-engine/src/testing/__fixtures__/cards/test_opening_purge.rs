use crate::testing::prelude::*;

pub const TEST_OPENING_PURGE: Card = Card {
    name: TestCardName("Test Opening Purge"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Opening Purge", cost![2]);
            opening_hand_action(vec![
                discard(7).affected_by(Hooked::<OpeningHandAction>::PLAYER),
            ]),
        }
    },
};
