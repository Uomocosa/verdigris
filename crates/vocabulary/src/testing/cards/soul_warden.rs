use crate::prelude::*;
pub const SOUL_WARDEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Soul Warden",
    definition: || {
        card! {
            cards::creature("Soul Warden", cost![W], pt!(1, 1)).subtype(HUMAN);
            whenever(another_creature().provided(ENTERS), |_| YOU.gain_life(1)),
        }
    },
};
// no test_usage necessary
