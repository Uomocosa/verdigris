use crate::prelude::*;
pub const CARESS_OF_PHYREXIA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Caress of Phyrexia",
    definition: || {
        cards::sorcery("Caress of Phyrexia", cost![3, B, B])
            .spell(target(1, PLAYER).do_(draw(3) & lose_life(3) & get(3 * POISON)))
    },
};
// no test_usage necessary
