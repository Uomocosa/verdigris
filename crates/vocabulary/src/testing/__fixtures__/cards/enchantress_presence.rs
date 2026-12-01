use crate::YOU;
use crate::card;
use crate::card_text;
use crate::cost;
use crate::terms;
use crate::testing;

pub const ENCHANTRESS_PRESENCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Enchantress's Presence",
    definition: || {
        card! {
            terms::CardDefinition::from_enchantment("Enchantress's Presence", cost![2, G]);
            card_text::whenever((card_text::enchantment_spell() & card_text::controlled_by(YOU)).cast(), card_text::draw(1)),
        }
    },
};
