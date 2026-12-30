use crate::prelude::*;
pub const AVIARY_MECHANIC: testing::ReferenceCard = testing::ReferenceCard {
    name: "Aviary Mechanic",
    definition: || {
        card! {
            cards::creature("Aviary Mechanic", cost![1, W], pt!(2, 2))
                .subtype(DWARF)
                .subtype(ARTIFICER);
            when(THIS.provided(ENTER), |_| {
                YOU.may(
                    choose(1, another(permanent()) & controlled_by(YOU))
                        .then(|chosen| put(chosen.object()).into(HAND.of(OWNER))),
                )
            }),
        }
    },
};
// no test_usage necessary
