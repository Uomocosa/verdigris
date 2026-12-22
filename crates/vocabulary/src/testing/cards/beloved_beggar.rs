use crate::prelude::*;

pub const BELOVED_BEGGAR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Beloved Beggar",
    definition: || {
        cards::double_faced(
            logic::DoubleFacedKind::Nonmodal,
            card! {
                cards::creature("Beloved Beggar", cost![1, W], pt!(0, 4))
                    .subtype(HUMAN)
                    .subtype(PEASANT);
                disturb(cost![4, W, W]),
            },
            card! {
                cards::creature("Generous Soul", cost![], pt!(4, 4)).subtype(SPIRIT);
                flying(),
                vigilance(),
                if_(THIS)
                    .would(PUT_INTO_GRAVEYARD)
                    .instead(events::MoveToZone::OBJECT.exile()),
            },
        )
    },
};
// no test_usage necessary
