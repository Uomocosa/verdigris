use crate::prelude::*;
pub const KOR_SKYFISHER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Kor Skyfisher",
    definition: || {
        card! {
            cards::creature("Kor Skyfisher", cost![1, W], pt!(2, 3))
                .subtype(KOR)
                .subtype(SOLDIER);
            flying(),
            when(THIS.provided(ENTER), |_| {
                choose(1, permanent() & controlled_by(YOU))
                    .then(|chosen| put(chosen.object()).into(HAND.of(OWNER)).into())
            }),
        }
    },
};
// no test_usage necessary
