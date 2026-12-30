use crate::prelude::*;
pub const BASILICA_SCREECHER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Basilica Screecher",
    definition: || {
        card! {
            cards::creature("Basilica Screecher", cost![1, B], pt!(1, 2)).subtype(BAT);
            flying(),
            extort(),
        }
    },
};
// no test_usage necessary
