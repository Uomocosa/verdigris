use crate::card;
use crate::cards;
use crate::cost;
use crate::events;
use crate::keywords;
use crate::pt;
use crate::rules;
use crate::statics;
use crate::testing;

pub const TEST_HEXPROOF_WAIVER: testing::Card = testing::Card {
    name: testing::TestCardName("Test Hexproof Waiver"),
    definition: || {
        card! {
            cards::creature("Test Hexproof Waiver", cost![1, U], pt!(1, 1));
            keywords::hexproof(),
            statics::this().allow(
                keywords::hexproof::CANT_BE_TARGETED,
                rules::Condition::True,
                events::BecomeTarget::TARGET,
            ),
        }
    },
};
