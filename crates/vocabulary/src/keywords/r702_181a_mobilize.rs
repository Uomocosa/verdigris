use crate::prelude::*;

/// 702.181a
///
/// Mobilize is a triggered ability. “Mobilize N” means “Whenever this creature attacks, create N
/// 1/1 red Warrior creature tokens. Those tokens enter tapped and attacking. Sacrifice them at
/// the beginning of the next end step.”
///
/// # Notes
///
/// 508.4. If a creature is put onto the battlefield attacking, its controller chooses which
/// defending player, planeswalker a defending player controls, or battle a defending player
/// protects it’s attacking as it enters the battlefield (unless the effect that put it onto the
/// battlefield specifies what it’s attacking). … Such creatures are “attacking” but, for the
/// purposes of trigger events and effects, they never “attacked.”
/// The engine has one defending player per combat (506.2/507.1), so the attack event's player is
/// used; choosing a planeswalker or battle is not modelled yet.
#[must_use]
pub fn mobilize(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.181/mobilize");

#[must_use]
pub(crate) fn warrior_token() -> logic::CardDefinition {
    cards::token([RED]).creature(pt!(1, 1)).subtype(WARRIOR).with_enter_tapped()
}

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    let count = u32::try_from(*n).unwrap_or(0);
    let token_definition: fn() -> logic::CardDefinition = warrior_token;
    modifications![whenever(THIS.provided(ATTACKS), |attack| {
        let defender = attack.player();
        creates(count, token_definition.into()).then(move |created| {
            attack_with(created.tokens(), defender)
                & delayed(at(the_next(END), |_| {
                    sacrifice_objects(terms::ArgRef::TriggerArg(RESULT_OBJECTS))
                }))
        })
    })]
}
