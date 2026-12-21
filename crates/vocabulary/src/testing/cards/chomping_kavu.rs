use crate::prelude::*;
pub const CHOMPING_KAVU: testing::ReferenceCard = testing::ReferenceCard {
    name: "Chomping Kavu",
    definition: || {
        card! {
            cards::creature("Chomping Kavu", cost![3, G], pt!(3, 3)).subtype(KAVU);
            backup(1),
            this().cant::<DeclareBlocker>(
                THIS.cant_be(blocked()).by(creature() & power().is(Value(2).or_less())),
            ),
        }
    },
};
// no test_usage necessary
