use crate::keywords;
use crate::prelude::*;

pub const SKY_SKIFF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Sky Skiff",
    definition: || {
        logic::CardDefinition::from_artifact("Sky Skiff", cost![2])
            .subtype(VEHICLE)
            .power_toughness(pt!(2, 3))
            .keyword(keywords::flying())
            .keyword(keywords::crew(1))
    },
};
// no test_usage necessary
