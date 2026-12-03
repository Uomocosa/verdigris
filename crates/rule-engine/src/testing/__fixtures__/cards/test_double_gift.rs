use crate::testing::prelude::*;

pub const TEST_DOUBLE_GIFT: Card = Card {
    name: TestCardName("Test Double Gift"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Double Gift", cost![2]);
            opening_hand_action(vec![
                gain_life(1).affected_by(Hooked::<OpeningHandAction>::PLAYER),
            ]),
            opening_hand_action(vec![
                gain_life(2).affected_by(Hooked::<OpeningHandAction>::PLAYER),
            ]),
        }
    },
};
