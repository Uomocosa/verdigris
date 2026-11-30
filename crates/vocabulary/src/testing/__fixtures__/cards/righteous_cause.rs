use crate::YOU;
use crate::abilities;
use crate::card;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::testing;

pub const RIGHTEOUS_CAUSE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Righteous Cause",
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Righteous Cause", cost![3, W, W]);
            abilities::whenever(effects::creature().attacks(), YOU.gain_life(1)),
        }
    },
};
