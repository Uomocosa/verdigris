use crate::prelude::*;
pub const MOGG_FLUNKIES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mogg Flunkies",
    definition: || {
        card! {
            cards::creature("Mogg Flunkies", cost![2, R], pt!(3, 3));
            this().restriction::<events::DeclareAttackers>(
                events::DeclareAttackers::ATTACKERS,
                count(events::DeclareAttackers::ATTACKERS).is(at_least(2)),
            ),
            this().restriction::<events::DeclareBlockers>(
                events::DeclareBlockers::BLOCKERS,
                count(events::DeclareBlockers::BLOCKERS).is(at_least(2)),
            ),
        }
    },
};
// no test_usage necessary
