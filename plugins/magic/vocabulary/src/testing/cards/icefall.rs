use crate::prelude::*;
pub const ICEFALL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Icefall",
    definition: || {
        cards::sorcery("Icefall", cost![2, R, R])
            .spell(destroy(target(1, artifact() | land())))
            .keyword(recover(cost![R, R]))
    },
};
// no test_usage necessary
