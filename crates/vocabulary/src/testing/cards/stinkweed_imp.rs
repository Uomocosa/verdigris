use crate::prelude::*;
pub const STINKWEED_IMP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Stinkweed Imp",
    definition: || {
        card! {
            cards::creature("Stinkweed Imp", cost![2, B], pt!(1, 2)).subtype(IMP);
            flying(),
            whenever(
                THIS.provided(DEAL_COMBAT_DAMAGE & recipient().is_a(creature())),
                |dealt| destroy(dealt.recipient()),
            ),
            dredge(5),
        }
    },
};
// no test_usage necessary
