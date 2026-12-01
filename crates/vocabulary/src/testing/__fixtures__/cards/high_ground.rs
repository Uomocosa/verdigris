use crate::YOU;
use crate::card;
use crate::card_text;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::testing;

pub const HIGH_GROUND: testing::ReferenceCard = testing::ReferenceCard {
    name: "High Ground",
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("High Ground", cost![W]);
            card_text::all(effects::creature() & effects::controlled_by(YOU)).can_block_an_additional_creature(),
        }
    },
};
