use crate::prelude::*;
pub const LIGHTNING_BOLT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Lightning Bolt",
    definition: || {
        cards::instant("Lightning Bolt", cost![R])
            .spell(THIS.deals(damage(3)).to(target(1, any_target())))
    },
};
// no test_usage necessary
