use crate::prelude::*;

pub const ADORNED_POUNCER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Adorned Pouncer",
    definition: || {
        card! {
            cards::creature("Adorned Pouncer", cost![1, W], pt!(1, 1)).subtype(CAT);
            double_strike(),
            eternalize(cost![3, W, W]),
        }
    },
};
// no test_usage necessary
