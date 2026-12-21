use crate::prelude::*;
pub const BLIND_HUNTER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Blind Hunter",
    definition: || {
        card! {
            cards::creature("Blind Hunter", cost![2, W, B], pt!(2, 2)).subtype(BAT);
            flying(),
            haunt(),
            when(THIS.provided(ENTER), |_| {
                target(1, player()).lose_life(2).then(|_| YOU.gain_life(2))
            }),
            when((permanent() & haunted_by(THIS)).provided(DIE), |_| {
                target(1, player()).lose_life(2).then(|_| YOU.gain_life(2))
            }),
        }
    },
};
// no test_usage necessary
