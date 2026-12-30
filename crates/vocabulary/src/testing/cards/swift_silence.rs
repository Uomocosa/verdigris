use crate::prelude::*;
pub const SWIFT_SILENCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Swift Silence",
    definition: || {
        cards::instant("Swift Silence", cost![2, W, U, U])
            .spell(counter(all(spell() & another(spell()))))
    },
};
// no test_usage necessary
