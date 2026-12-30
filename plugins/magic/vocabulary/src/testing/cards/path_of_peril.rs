use crate::keywords;
use crate::prelude::*;
pub const PATH_OF_PERIL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Path of Peril",
    definition: || {
        cards::sorcery("Path of Peril", cost![1, B, B])
            .keyword(keywords::cleave(cost![4, W, B]))
            .spell(destroy(all(
                creature() & keywords::bracketed(mana_value().is(at_most(2)))
            )))
    },
};
// no test_usage necessary
