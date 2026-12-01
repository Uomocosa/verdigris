use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::events;
use crate::pt;
use crate::rules;
use crate::testing;

pub const MOGG_FLUNKIES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mogg Flunkies",
    definition: || {
        card! {
            cards::creature("Mogg Flunkies", cost![2, R], pt!(3, 3));
            card_text::this().restriction::<events::DeclareAttackers>(
                events::DeclareAttackers::ATTACKERS,
                rules::count(events::DeclareAttackers::ATTACKERS).is(rules::Value(2).or_more()),
            ),
            card_text::this().restriction::<events::DeclareBlockers>(
                events::DeclareBlockers::BLOCKERS,
                rules::count(events::DeclareBlockers::BLOCKERS).is(rules::Value(2).or_more()),
            ),
        }
    },
};
