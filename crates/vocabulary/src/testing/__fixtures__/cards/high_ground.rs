use crate::YOU;
use crate::card;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::statics;
use crate::testing;

pub const HIGH_GROUND: testing::ReferenceCard = testing::ReferenceCard {
    name: "High Ground",
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("High Ground", cost![W]);
            statics::all(effects::creature() & effects::controlled_by(YOU)).can_block_an_additional_creature(),
        }
    },
};
