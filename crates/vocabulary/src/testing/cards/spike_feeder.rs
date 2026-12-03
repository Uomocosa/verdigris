use crate::prelude::*;
pub const SPIKE_FEEDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spike Feeder",
    definition: || {
        card! {
            cards::creature("Spike Feeder", cost![1, G, G], pt!(0, 0));
            enters_with(2 * PLUS_ONE_PLUS_ONE),
        }
    },
};
// no test_usage necessary
