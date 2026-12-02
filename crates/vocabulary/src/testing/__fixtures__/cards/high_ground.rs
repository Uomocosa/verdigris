use crate::prelude::*;
pub const HIGH_GROUND: testing::ReferenceCard = testing::ReferenceCard {
    name: "High Ground",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("High Ground", cost![W]);
            card_text::all(card_text::creature() & card_text::controlled_by(YOU)).can_block_an_additional_creature(),
        }
    },
};
