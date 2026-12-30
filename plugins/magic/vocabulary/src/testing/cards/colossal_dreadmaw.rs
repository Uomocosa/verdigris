use crate::prelude::*;

pub const COLOSSAL_DREADMAW: testing::ReferenceCard = testing::ReferenceCard {
    name: "Colossal Dreadmaw",
    definition: || {
        card! {
            cards::creature("Colossal Dreadmaw", cost![4, G, G], pt!(6, 6))
                .subtype(DINOSAUR);
            trample()
        }
    },
};
// no test_usage necessary
