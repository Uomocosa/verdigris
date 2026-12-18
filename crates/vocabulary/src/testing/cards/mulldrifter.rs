use crate::prelude::*;
pub const MULLDRIFTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mulldrifter",
    definition: || {
        card! {
            cards::creature("Mulldrifter", cost![4, U], pt!(2, 2)).subtype(ELEMENTAL);
            flying(),
            when(THIS.provided(ENTER), |_| draw(2)),
            evoke(cost![2, U])
        }
    },
};
// no test_usage necessary
