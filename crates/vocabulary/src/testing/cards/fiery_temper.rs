use crate::prelude::*;
pub const FIERY_TEMPER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Fiery Temper",
    definition: || {
        cards::instant("Fiery Temper", cost![1, R, R])
            .spell(THIS.deal(damage(3)).to(target(1, any_target())))
            .keyword(madness(cost![R]))
    },
};
// no test_usage necessary
