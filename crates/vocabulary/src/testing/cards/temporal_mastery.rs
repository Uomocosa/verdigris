use crate::prelude::*;
pub const TEMPORAL_MASTERY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Temporal Mastery",
    definition: || {
        cards::sorcery("Temporal Mastery", cost![5, U, U])
            .spell(take_an_extra_turn().then(|_| exile(THIS).into()))
            .keyword(miracle(cost![1, U]))
    },
};
// no test_usage necessary
