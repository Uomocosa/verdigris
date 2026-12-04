use crate::prelude::*;
pub const DISFIGURE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Disfigure",
    definition: || {
        cards::instant("Disfigure", cost![B])
            .spell(target(1, creature()).get(pt!(-2, -2)).until_end_of_turn())
    },
};
// no test_usage necessary
