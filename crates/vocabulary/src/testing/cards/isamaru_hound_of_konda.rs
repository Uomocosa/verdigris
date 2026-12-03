use crate::prelude::*;
pub const ISAMARU_HOUND_OF_KONDA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Isamaru, Hound of Konda",
    definition: || {
        cards::creature("Isamaru, Hound of Konda", cost![W], pt!(2, 2))
            .supertype(terms::Supertype::Legendary)
    },
};
// no test_usage necessary
