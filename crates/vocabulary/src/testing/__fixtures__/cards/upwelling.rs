use crate::PLAYER;
use crate::card;
use crate::card_text;
use crate::cards;
use crate::cost;
use crate::testing;

pub const UPWELLING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Upwelling",
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Upwelling", cost![3, G]);
            card_text::all(PLAYER).dont_lose_unspent_mana(),
        }
    },
};
