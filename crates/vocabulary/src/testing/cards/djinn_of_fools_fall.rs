use crate::keywords;
use crate::prelude::*;
pub const DJINN_OF_FOOLS_FALL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Djinn of Fool's Fall",
    definition: || {
        cards::creature("Djinn of Fool's Fall", cost![4, U], pt!(4, 3))
            .keyword(keywords::flying())
            .keyword(keywords::plot(cost![3, U]))
    },
};
// no test_usage necessary
