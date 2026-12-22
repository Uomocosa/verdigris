use crate::keywords;
use crate::prelude::*;
pub const SAW_IT_COMING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Saw It Coming",
    definition: || {
        cards::instant("Saw It Coming", cost![1, U, U])
            .spell(counter(target(1, spell())))
            .keyword(keywords::foretell(cost![1, U]))
    },
};
// no test_usage necessary
