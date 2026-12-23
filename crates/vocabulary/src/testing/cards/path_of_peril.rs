use crate::keywords;
use crate::prelude::*;
pub const PATH_OF_PERIL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Path of Peril",
    definition: || {
        cards::sorcery("Path of Peril", cost![1, B, B])
            .keyword(keywords::cleave(cost![4, W, B]))
            .spell(destroy_all(
                creature() & keywords::bracketed(mana_value().is(Value(2).or_less())),
            ))
    },
};
// no test_usage necessary
