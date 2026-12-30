use crate::testing::prelude::*;

pub const KJELDORAN_FROSTBEAST: Card = Card {
    name: TestCardName("Kjeldoran Frostbeast"),
    definition: || {
        card! {
            cards::creature("Kjeldoran Frostbeast", cost![3, G, W], pt!(2, 4));
            at(
                at_end_of_combat(),
                |_| destroy(all(creature() & blocking_or_blocked_by(THIS))),
            ),
        }
    },
};
