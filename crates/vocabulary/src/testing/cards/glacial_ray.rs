use crate::prelude::*;
pub const GLACIAL_RAY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Glacial Ray",
    definition: || {
        cards::instant("Glacial Ray", cost![1, R])
            .subtype(ARCANE)
            .spell(THIS.deal(damage(2)).to(target(1, any_target())))
            .keyword(splice_onto(subtype(ARCANE), cost![1, R]))
    },
};
// no test_usage necessary
