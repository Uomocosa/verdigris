use crate::prelude::*;
pub const SCROLL_THIEF: testing::ReferenceCard = testing::ReferenceCard {
    name: "Scroll Thief",
    definition: || {
        card! {
            cards::creature("Scroll Thief", cost![2, U], pt!(1, 3));
            whenever(
                THIS.provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
                |_| draw(1),
            ),
        }
    },
};
// no test_usage necessary
