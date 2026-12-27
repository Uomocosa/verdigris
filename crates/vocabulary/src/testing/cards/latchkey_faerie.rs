use crate::prelude::*;
pub const LATCHKEY_FAERIE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Latchkey Faerie",
    definition: || {
        card! {
            cards::creature("Latchkey Faerie", cost![3, U], pt!(3, 1))
                .subtype(FAERIE)
                .subtype(ROGUE);
            flying(),
            prowl(cost![2, U]),
            when(
                THIS.provided(ENTER)
                    .if_(cost(terms::KeywordId("702.76a/prowl")).was_paid()),
                |_| draw(1)
            )
        }
    },
};
// no test_usage necessary
