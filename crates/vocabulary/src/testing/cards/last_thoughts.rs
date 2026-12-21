use crate::keywords;
use crate::prelude::*;
pub const LAST_THOUGHTS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Last Thoughts",
    definition: || {
        cards::sorcery("Last Thoughts", cost![3, U])
            .spell(draw(1) & keywords::cipher::encoded_on())
            .keyword(cipher())
    },
};
// no test_usage necessary
