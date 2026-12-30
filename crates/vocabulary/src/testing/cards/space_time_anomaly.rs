use crate::prelude::*;
pub const SPACE_TIME_ANOMALY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Space-Time Anomaly",
    definition: || {
        cards::sorcery("Space-Time Anomaly", cost![2, W, U])
            .spell(target(1, PLAYER).mill(life().of(YOU)))
    },
};
// no test_usage necessary
