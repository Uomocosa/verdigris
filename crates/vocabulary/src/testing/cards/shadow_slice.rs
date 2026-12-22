use crate::keywords;
use crate::prelude::*;
pub const SHADOW_SLICE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Shadow Slice",
    definition: || {
        cards::sorcery("Shadow Slice", cost![4, B])
            .spell(
                target(1, player() & controlled_by(OPPONENT)).lose_life(3)
                    & keywords::cipher::encoded_on(),
            )
            .keyword(cipher())
    },
};
// no test_usage necessary
