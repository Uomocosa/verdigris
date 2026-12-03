use crate::prelude::*;
pub const MOGG_FLUNKIES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mogg Flunkies",
    definition: || {
        card! {
            cards::creature("Mogg Flunkies", cost![2, R], pt!(3, 3));
            this().restriction::<events::DeclareAttackers>(
                events::DeclareAttackers::ATTACKERS,
                count(events::DeclareAttackers::ATTACKERS).is(terms::Value(2).or_more()),
            ),
            this().restriction::<events::DeclareBlockers>(
                events::DeclareBlockers::BLOCKERS,
                count(events::DeclareBlockers::BLOCKERS).is(terms::Value(2).or_more()),
            ),
        }
    },
};
// no test_usage necessary
