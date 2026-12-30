use crate::keywords;
use crate::prelude::*;
pub const BURST_LIGHTNING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Burst Lightning",
    definition: || {
        cards::instant("Burst Lightning", cost![R]).keyword(keywords::kicker(cost![4])).spell(
            THIS.deal(damage(4))
                .to(target(1, any_target()))
                .if_(keywords::was_kicked())
                .otherwise(THIS.deal(damage(2)).to(target(1, any_target()))),
        )
    },
};
// no test_usage necessary
