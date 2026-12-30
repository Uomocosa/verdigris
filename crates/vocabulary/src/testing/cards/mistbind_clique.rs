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
            champion(permanent() & FAERIE),
            whenever((permanent() & FAERIE).provided(CHAMPIONED & this_way()), |_| {
                tap(all(land() & controlled_by(target(1, PLAYER))))
            }),
        }
    },
};
// no test_usage necessary
