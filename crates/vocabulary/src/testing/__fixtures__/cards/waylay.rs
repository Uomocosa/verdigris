use crate::THIS;
use crate::card;
use crate::card_text;
use crate::cards;
use crate::cost;
use crate::effects;
use crate::pt;
use crate::terms;
use crate::testing;

pub const KNIGHT_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Knight",
    definition: || {
        card! {
            cards::creature("Knight", cost![W], pt!(2, 2));
            card_text::at(
                terms::TriggerEvent::beginning_of_next_cleanup(),
                effects::exile(THIS),
            ),
        }
    },
};

pub const WAYLAY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Waylay",
    definition: || {
        cards::instant("Waylay", cost![2, W])
            .spell(effects::creates(3, KNIGHT_TOKEN.definition.into()))
    },
};
