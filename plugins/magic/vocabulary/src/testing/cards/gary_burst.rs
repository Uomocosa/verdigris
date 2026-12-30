use crate::keywords;
use crate::prelude::*;
pub const GARY_BURST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gary Burst",
    definition: || {
        cards::instant("Gary Burst", cost![R])
            .keyword(keywords::kicker(cost![4]))
            .keyword(keywords::kicker(cost![2]))
            .spell(
                THIS.deal(damage(4))
                    .to(target(1, any_target()))
                    .if_(keywords::was_kicked())
                    .otherwise(THIS.deal(damage(2)).to(target(1, any_target()))),
            )
    },
};
// no test_usage necessary
