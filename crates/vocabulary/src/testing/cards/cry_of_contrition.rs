use crate::prelude::*;
pub const CRY_OF_CONTRITION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cry of Contrition",
    definition: || {
        card! {
            cards::sorcery("Cry of Contrition", cost![B]);
            target(1, player()).discard(1),
            haunt(),
            when((permanent() & haunted_by(THIS)).provided(DIE), |_| {
                target(1, player()).discard(1)
            }),
        }
    },
};
// no test_usage necessary
