use crate::testing::prelude::*;

pub const MOGG_FLUNKIES: Card = Card {
    name: TestCardName("Mogg Flunkies"),
    definition: || {
        card! {
            cards::creature("Mogg Flunkies", cost![2, R], pt!(3, 3));
            this().restriction::<DeclareAttackers>(
                DeclareAttackers::ATTACKERS,
                count(DeclareAttackers::ATTACKERS).is(Value(2).or_more()),
            ),
            this().restriction::<DeclareBlockers>(
                DeclareBlockers::BLOCKERS,
                count(DeclareBlockers::BLOCKERS).is(Value(2).or_more()),
            ),
        }
    },
};
