use crate::prelude::*;
pub const THOUGHT_REFLECTION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Thought Reflection",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Thought Reflection", cost![4, U, U]);
            if_you().would::<events::Draw>().instead(terms::EventTemplate::Draw {
                who: events::Draw::PLAYER.into(),
                amount: terms::Amount::Fixed(2),
            }),
        }
    },
};
