use crate::card;
use crate::cards;
use crate::cost;
use crate::events;
use crate::keywords;
use crate::pt;
use crate::rules;
use crate::statics;
use crate::testing;

pub const TEST_HEXPROOF_COMPOUND_WAIVER: testing::Card = testing::Card {
    name: testing::TestCardName("Test Hexproof Compound Waiver"),
    definition: || {
        card! {
            cards::creature("Test Hexproof Compound Waiver", cost![1, U], pt!(1, 1));
            keywords::hexproof(),
            keywords::flying(),
            statics::this().allow(
                keywords::hexproof::CANT_BE_TARGETED,
                rules::has_keyword(keywords::flying().id).of(events::BecomeTarget::TARGET)
                    & rules::Condition::True.of(events::BecomeTarget::TARGET.controller()),
                events::BecomeTarget::TARGET,
            ),
        }
    },
};
