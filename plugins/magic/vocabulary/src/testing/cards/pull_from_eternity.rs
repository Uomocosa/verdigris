use crate::prelude::*;
pub const PULL_FROM_ETERNITY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Pull from Eternity",
    definition: || {
        cards::instant("Pull from Eternity", cost![W])
            .spell(put(target(1, card() & in_zone(EXILE))).into(GRAVEYARD.of(OWNER)))
    },
};
// no test_usage necessary
