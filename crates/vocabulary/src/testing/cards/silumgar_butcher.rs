use crate::prelude::*;
pub const SILUMGAR_BUTCHER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Silumgar Butcher",
    definition: || {
        card! {
            cards::creature("Silumgar Butcher", cost![4, B], pt!(3, 3))
                .subtype(ZOMBIE)
                .subtype(DJINN);
            exploit(),
            when(THIS.provided(EXPLOITS_A_CREATURE), |_| {
                target(1, creature()).get(pt!(-3, -3)).until_end_of_turn()
            }),
        }
    },
};
// no test_usage necessary
