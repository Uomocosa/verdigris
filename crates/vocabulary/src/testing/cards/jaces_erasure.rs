use crate::prelude::*;
pub const JACES_ERASURE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Jace's Erasure",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Jace's Erasure", cost![1, U]);
            whenever(YOU.provided(DRAW), |_| YOU.may(target(1, PLAYER).mill(1))),
        }
    },
};
// no test_usage necessary
