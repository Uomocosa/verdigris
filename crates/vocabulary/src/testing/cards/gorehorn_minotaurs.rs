use crate::prelude::*;
pub const GOREHORN_MINOTAURS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gorehorn Minotaurs",
    definition: || {
        card! {
            cards::creature("Gorehorn Minotaurs", cost![2, R, R], pt!(3, 3))
                .subtype(MINOTAUR)
                .subtype(WARRIOR);
            keywords::bloodthirst(2),
        }
    },
};
// no test_usage necessary
