use crate::prelude::*;
pub const MURK_DWELLERS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Murk Dwellers",
    definition: || {
        card! {
            cards::creature("Murk Dwellers", cost![3, B], pt!(2, 2));
            whenever(THIS.provided(ATTACKS_AND_ISNT_BLOCKED), |_| THIS.get(pt!(+2, +0)).until_end_of_combat()),
        }
    },
};
// no test_usage necessary
