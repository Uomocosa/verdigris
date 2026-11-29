use crate::testing::prelude::*;

pub const MURK_DWELLERS: Card = Card {
    name: TestCardName("Murk Dwellers"),
    definition: || {
        card! {
            cards::creature("Murk Dwellers", cost![3, B], pt!(2, 2));
            whenever(THIS.attacks_and_isnt_blocked(), THIS.get(pt!(+2, +0)).until_end_of_combat()),
        }
    },
};
