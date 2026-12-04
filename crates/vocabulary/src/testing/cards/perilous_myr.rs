use crate::prelude::*;
pub const PERILOUS_MYR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Perilous Myr",
    definition: || {
        card! {
            cards::artifact_creature("Perilous Myr", cost![2], pt!(1, 1)).subtype(MYR);
            when(THIS.provided(DIES), |_| THIS.deal(damage(2)).to(target(1, any_target()))),
        }
    },
};
// no test_usage necessary
