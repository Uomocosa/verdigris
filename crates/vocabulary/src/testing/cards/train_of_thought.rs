use crate::keywords;
use crate::prelude::*;
pub const TRAIN_OF_THOUGHT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Train of Thought",
    definition: || {
        cards::sorcery("Train of Thought", cost![1, U])
            .keyword(keywords::replicate(cost![1, U]))
            .spell(draw(1))
    },
};
// no test_usage necessary
