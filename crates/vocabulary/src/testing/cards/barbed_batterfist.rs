use crate::prelude::*;

pub const BARBED_BATTERFIST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Barbed Batterfist",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Barbed Batterfist", cost![1, R]).subtype(EQUIPMENT);
            for_mirrodin(),
            statics::equipped().get(pt!(1, -1)),
            equip(cost![1]),
        }
    },
};
// no test_usage necessary
