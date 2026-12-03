use crate::prelude::*;
pub const LABORATORY_MANIAC: testing::ReferenceCard = testing::ReferenceCard {
    name: "Laboratory Maniac",
    definition: || {
        card! {
            cards::creature("Laboratory Maniac", cost![2, U], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(WIZARD);
            if_you().would::<events::DrawFromEmptyLibrary>().instead(YOU.win_the_game()),
        }
    },
};
// no test_usage necessary
