use crate::prelude::*;
pub const KNIGHT_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Knight",
    definition: || {
        card! {
            cards::creature("Knight", cost![W], pt!(2, 2));
            at(
                terms::TriggerEvent::beginning_of_next_cleanup(),
                exile(THIS),
            ),
        }
    },
};

pub const WAYLAY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Waylay",
    definition: || {
        cards::instant("Waylay", cost![2, W]).spell(creates(3, KNIGHT_TOKEN.definition.into()))
    },
};
// no test_usage necessary
