use crate::prelude::*;

pub const POUNCING_JAGUAR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Pouncing Jaguar",
    definition: || {
        card! {
            cards::creature("Pouncing Jaguar", cost![G], pt!(2, 2)).subtype(CAT);
            echo(cost![G]),
        }
    },
};
// no test_usage necessary
