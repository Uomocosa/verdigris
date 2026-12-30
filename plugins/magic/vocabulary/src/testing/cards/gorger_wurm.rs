use crate::prelude::*;
pub const GORGER_WURM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gorger Wurm",
    definition: || {
        card! {
            cards::creature("Gorger Wurm", cost![3, R, G], pt!(5, 5)).subtype(WURM);
            devour(1),
        }
    },
};
// no test_usage necessary
