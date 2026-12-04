use crate::prelude::*;
pub const RIGHTEOUS_CAUSE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Righteous Cause",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Righteous Cause", cost![3, W, W]);
            whenever(creature().provided(ATTACKS), |_| YOU.gain_life(1)),
        }
    },
};
// no test_usage necessary
