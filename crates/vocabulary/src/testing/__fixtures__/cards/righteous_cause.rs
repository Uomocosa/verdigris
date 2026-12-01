use crate::YOU;
use crate::card;
use crate::card_text;
use crate::cost;
use crate::terms;
use crate::testing;

pub const RIGHTEOUS_CAUSE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Righteous Cause",
    definition: || {
        card! {
            terms::CardDefinition::from_enchantment("Righteous Cause", cost![3, W, W]);
            card_text::whenever(card_text::creature().attacks(), YOU.gain_life(1)),
        }
    },
};
