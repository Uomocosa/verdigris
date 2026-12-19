use crate::keywords;
use crate::prelude::*;
pub const COASTAL_DISCOVERY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Coastal Discovery",
    definition: || {
        cards::sorcery("Coastal Discovery", cost![3, U])
            .keyword(keywords::awaken(cost![5, U]))
            .spell(keywords::awakened_land(4) & draw(2))
    },
};
// no test_usage necessary
