use crate::YOU;
use crate::abilities;
use crate::card;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::testing;

pub const ENCHANTRESS_PRESENCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Enchantress's Presence",
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Enchantress's Presence", cost![2, G]);
            abilities::whenever((effects::enchantment_spell() & effects::controlled_by(YOU)).cast(), effects::draw(1)),
        }
    },
};
