use crate::prelude::*;
pub const MURK_DWELLERS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Murk Dwellers",
    definition: || {
        card! {
            cards::creature("Murk Dwellers", cost![3, B], pt!(2, 2));
            card_text::whenever(THIS.attacks_and_isnt_blocked(), THIS.get(pt!(+2, +0)).until_end_of_combat()),
        }
    },
};
