use crate::prelude::*;
pub const KNIGHT_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Knight Token",
    definition: || {
        card! {
            cards::token([WHITE]).creature(pt!(2, 2)).subtype(KNIGHT);
            at(
                TypedTrigger::beginning_of_next_cleanup(),
                |_| exile(THIS),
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
