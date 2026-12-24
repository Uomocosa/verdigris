use crate::prelude::*;
pub const LAST_THOUGHTS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Last Thoughts",
    definition: || cards::sorcery("Last Thoughts", cost![3, U]).spell(draw(1)).keyword(cipher()),
};
// no test_usage necessary
