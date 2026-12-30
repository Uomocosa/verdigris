use crate::testing::prelude::*;

pub const PARAPET_WATCHERS: Card = Card {
    name: TestCardName("Parapet Watchers"),
    definition: || {
        card! {
            cards::creature("Parapet Watchers", cost![2, U], pt!(2, 2))
                .subtype(vocabulary::KITHKIN)
                .subtype(vocabulary::SOLDIER);
            activated(cost![W/U], THIS.get(pt!(+0, +1)).until_end_of_turn()),
        }
    },
};
