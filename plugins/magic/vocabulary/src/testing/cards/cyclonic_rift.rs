use crate::keywords;
use crate::prelude::*;
pub const CYCLONIC_RIFT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cyclonic Rift",
    definition: || {
        card! {
            cards::instant("Cyclonic Rift", cost![1, U]);
            put(target(1, permanent() & !land() & controlled_by(OPPONENT))).into(HAND.of(OWNER)),
            keywords::overload(cost![6, U]),
        }
    },
};
// no test_usage necessary
