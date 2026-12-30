use crate::prelude::*;

pub const APPLIED_BIOMANCY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Applied Biomancy",
    definition: || {
        cards::instant("Applied Biomancy", cost![G, U]).spell(choose_one_or_both([
            target(1, creature()).get(pt!(+1, +1)).until_end_of_turn(),
            put(target(1, creature())).into(HAND.of(OWNER)).into(),
        ]))
    },
};
// no test_usage necessary
