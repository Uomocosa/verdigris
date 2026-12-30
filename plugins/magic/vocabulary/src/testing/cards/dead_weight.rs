use crate::prelude::*;
pub const DEAD_WEIGHT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Dead Weight",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Dead Weight", cost![B]).subtype(AURA);
            enchant(creature()),
            statics::enchanted().get(pt!(-2, -2)),
        }
    },
};
// no test_usage necessary
