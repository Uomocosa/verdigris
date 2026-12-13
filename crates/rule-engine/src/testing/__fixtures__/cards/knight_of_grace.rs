use crate::testing::prelude::*;

pub const KNIGHT_OF_GRACE: Card = Card {
    name: TestCardName("Knight of Grace"),
    definition: || {
        card! {
            cards::creature("Knight of Grace", cost![1, W], pt!(2, 2))
                .subtype(cards::HUMAN)
                .subtype(vocabulary::KNIGHT);
            first_strike(),
            hexproof_from(black()),
            this().get_pt(1, 0).as_long_as(count(permanent() & black()).is(Value(1).or_more())),
        }
    },
};
