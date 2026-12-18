use crate::keywords;
use crate::prelude::*;
pub const LIGHTKEEPER_OF_EMERIA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Lightkeeper of Emeria",
    definition: || {
        cards::creature("Lightkeeper of Emeria", cost![3, W], pt!(2, 4))
            .subtype(ANGEL)
            .keyword(keywords::multikicker(cost![W]))
            .keyword(flying())
            .when(THIS.provided(ENTER), |_| {
                gain_life(terms::KeywordAmount(2) * keywords::r702_33c_multikicker::times_kicked())
            })
    },
};
// no test_usage necessary
