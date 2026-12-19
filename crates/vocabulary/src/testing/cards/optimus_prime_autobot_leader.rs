use crate::keywords;
use crate::prelude::*;
pub const OPTIMUS_PRIME_AUTOBOT_LEADER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Optimus Prime, Autobot Leader",
    definition: || {
        logic::CardDefinition::from_artifact("Optimus Prime, Autobot Leader", cost![])
            .supertype(terms::Supertype::Legendary)
            .subtype(VEHICLE)
            .power_toughness(pt!(6, 8))
            .keyword(keywords::living_metal())
            .keyword(keywords::trample())
    },
};
// no test_usage necessary
