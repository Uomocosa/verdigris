use crate::card;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::events;
use crate::pt;
use crate::terms;
use crate::testing;

pub const MOGG_FLUNKIES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mogg Flunkies",
    definition: || {
        card! {
            cards::creature("Mogg Flunkies", cost![2, R], pt!(3, 3));
            card_text::this().restriction::<events::DeclareAttackers>(
                events::DeclareAttackers::ATTACKERS,
                card_text::count(events::DeclareAttackers::ATTACKERS).is(terms::Value(2).or_more()),
            ),
            card_text::this().restriction::<events::DeclareBlockers>(
                events::DeclareBlockers::BLOCKERS,
                card_text::count(events::DeclareBlockers::BLOCKERS).is(terms::Value(2).or_more()),
            ),
        }
    },
};
