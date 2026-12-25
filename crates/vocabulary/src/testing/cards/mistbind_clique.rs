use crate::prelude::*;
pub const MISTBIND_CLIQUE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mistbind Clique",
    definition: || {
        card! {
            cards::creature("Mistbind Clique", cost![3, U], pt!(4, 4))
                .subtype(FAERIE)
                .subtype(WIZARD);
            flash(),
            flying(),
            champion(permanent() & subtype(FAERIE)),
            whenever((permanent() & subtype(FAERIE)).provided(CHAMPIONED), |_| {
                each(land() & controlled_by(target(1, player()))).tap()
            }),
        }
    },
};
// no test_usage necessary
