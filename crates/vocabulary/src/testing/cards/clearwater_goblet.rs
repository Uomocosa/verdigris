use crate::prelude::*;
pub const CLEARWATER_GOBLET: testing::ReferenceCard = testing::ReferenceCard {
    name: "Clearwater Goblet",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Clearwater Goblet", cost![5]);
            sunburst(),
            at(beginning_of(UPKEEP).of(YOU), |_| {
                YOU.may(gain_life(counters_of(CHARGE, THIS)))
            }),
        }
    },
};
// no test_usage necessary
