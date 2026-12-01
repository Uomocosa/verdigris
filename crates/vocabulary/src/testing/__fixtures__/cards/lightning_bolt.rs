use crate::THIS;
use crate::any_target;
use crate::card_text;
use crate::card_text::cards;
use crate::cost;
use crate::rules;
use crate::testing;

pub const LIGHTNING_BOLT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Lightning Bolt",
    definition: || {
        cards::instant("Lightning Bolt", cost![R])
            .spell(THIS.deals(rules::damage(3)).to(card_text::target(1, any_target())))
    },
};
