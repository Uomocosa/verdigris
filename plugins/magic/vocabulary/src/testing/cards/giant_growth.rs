use crate::prelude::*;
pub const GIANT_GROWTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Giant Growth",
    definition: || {
        cards::instant("Giant Growth", cost![G])
            .spell(target(1, creature()).get(pt!(3, 3)).until_end_of_turn())
    },
};
// no test_usage necessary
