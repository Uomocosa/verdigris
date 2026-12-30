use crate::prelude::*;

pub const FLESHWRITHER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Fleshwrither",
    definition: || {
        card! {
            cards::creature("Fleshwrither", cost![2, B, B], pt!(3, 3)).subtype(HORROR);
            transfigure(cost![1, B, B])
        }
    },
};
// no test_usage necessary
