use crate::prelude::*;

pub const FLAYER_HUSK: testing::ReferenceCard = testing::ReferenceCard {
    name: "Flayer Husk",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Flayer Husk", cost![1]).subtype(EQUIPMENT);
            living_weapon(),
            statics::equipped().get(pt!(1, 1)),
            equip(cost![2]),
        }
    },
};
// no test_usage necessary
