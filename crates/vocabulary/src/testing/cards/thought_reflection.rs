use crate::prelude::*;
pub const THOUGHT_REFLECTION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Thought Reflection",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Thought Reflection", cost![4, U, U]);
            if_you().would::<events::Draw>().instead(draw(2).affected_by(events::Draw::PLAYER)),
        }
    },
};
// no test_usage necessary
