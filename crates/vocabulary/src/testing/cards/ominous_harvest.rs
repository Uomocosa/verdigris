use crate::keywords;
use crate::prelude::*;
pub const OMINOUS_HARVEST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ominous Harvest",
    definition: || {
        cards::sorcery("Ominous Harvest", cost![2, B])
            .keyword(keywords::gravestorm())
            .spell(target(1, PLAYER).do_(draw(1) & lose_life(1)))
    },
};
// no test_usage necessary
