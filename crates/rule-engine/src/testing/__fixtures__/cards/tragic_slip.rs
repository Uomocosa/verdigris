use crate::cards;
use crate::cost;
use crate::creature;
use crate::effects;
use crate::pt;
use crate::rules;
use crate::testing;

pub const TRAGIC_SLIP: testing::Card = testing::Card {
    name: testing::TestCardName("Tragic Slip"),
    definition: || {
        cards::instant("Tragic Slip", cost![B]).spell(effects::Effect {
            kind: effects::EffectKind::Conditional {
                when: rules::happened(effects::creature().died()).this_turn(),
                then: Box::new(effects::get(pt!(-13, -13)).kind),
                otherwise: Box::new(effects::get(pt!(-1, -1)).kind),
            },
            target: Some(effects::target(1, creature())),
            follow_ups: [None, None, None, None],
            duration: effects::Duration::UntilEndOfTurn,
            affected: None,
        })
    },
};
