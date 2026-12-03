use crate::prelude::*;
pub const RIGHTEOUS_CAUSE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Righteous Cause",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Righteous Cause", cost![3, W, W]);
            card_text::whenever(card_text::creature().provided(ATTACKS), YOU.gain_life(1)),
        }
    },
};
