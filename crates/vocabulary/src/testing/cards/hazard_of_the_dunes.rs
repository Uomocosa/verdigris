use crate::prelude::*;
use crate::testing;

pub const HAZARD_OF_THE_DUNES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Hazard of the Dunes",
    definition: || {
        card! {
            cards::creature("Hazard of the Dunes", cost![3, G], pt!(4, 4)).subtype(WURM);
            reach(),
            trample(),
            exhaust(cost![6, G], put_counters(3 * PLUS_ONE_PLUS_ONE).on(THIS)),
        }
    },
};
// no test_usage necessary
