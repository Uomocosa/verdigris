use crate::prelude::*;

pub const FATEFUL_DISCOVERY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Fateful Discovery",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Fateful Discovery", cost![3, U, U]);
            whenever((artifact() & controlled_by(YOU)).provided(ENTER), |_| draw(1)),
        }
    },
};
// no test_usage necessary
