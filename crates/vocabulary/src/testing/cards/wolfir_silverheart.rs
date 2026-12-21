use crate::prelude::*;
pub const WOLFIR_SILVERHEART: testing::ReferenceCard = testing::ReferenceCard {
    name: "Wolfir Silverheart",
    definition: || {
        card! {
            cards::creature("Wolfir Silverheart", cost![3, G, G], pt!(4, 4))
                .subtype(WOLF)
                .subtype(WARRIOR);
            soulbond(),
            all(creature() & (logic::Filter::source() | paired_with(THIS)))
                .get_pt(4, 4)
                .as_long_as(paired().of(THIS)),
        }
    },
};
// no test_usage necessary
