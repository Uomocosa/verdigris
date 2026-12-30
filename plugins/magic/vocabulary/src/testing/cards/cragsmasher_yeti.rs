use crate::prelude::*;
pub const CRAGSMASHER_YETI: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cragsmasher Yeti",
    definition: || {
        card! {
            cards::creature("Cragsmasher Yeti", cost![4, R, R], pt!(4, 2)).subtype(YETI);
            mountaincycling(cost![2]),
            backup(2),
            trample(),
        }
    },
};
// no test_usage necessary
