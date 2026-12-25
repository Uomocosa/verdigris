use crate::keywords;
use crate::prelude::*;
pub const GARY_LIGHTKEEPER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Lightkeeper",
    definition: || {
        cards::creature("Gary Lightkeeper", cost![3, W], pt!(2, 4))
            .subtype(ANGEL)
            .keyword(keywords::kicker(cost![1]))
            .keyword(keywords::kicker(cost![2]))
            .when(THIS.provided(ENTER), |_| {
                gain_life(terms::KeywordAmount(2) * keywords::times_kicked())
            })
    },
};
// no test_usage necessary
