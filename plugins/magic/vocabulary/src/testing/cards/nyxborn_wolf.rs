use crate::prelude::*;

pub const NYXBORN_WOLF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Nyxborn Wolf",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Nyxborn Wolf", cost![2, G])
                .creature(pt!(3, 1))
                .subtype(WOLF);
            bestow(cost![4, G]),
            statics::enchanted().get(pt!(3, 1)),
        }
    },
};
// no test_usage necessary
