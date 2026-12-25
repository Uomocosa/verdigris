use crate::prelude::*;
use crate::testing;

pub const BITTERBLOSSOM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bitterblossom",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Bitterblossom", cost![1, B])
                .kindred()
                .subtype(FAERIE);
            at(beginning_of(UPKEEP).of(YOU), |_| {
                YOU.lose_life(1)
                    .then(|_| creates(1, testing::tokens::FAERIE_ROGUE_TOKEN.definition).into())
            }),
        }
    },
};
// no test_usage necessary
