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
/// the defending player and `attack_with(.., attack.player())` names it (508.4). With several
/// defending players the controller's choice is not modelled:
///
/// 802.2. As the combat phase starts, the attacking player doesn’t choose an opponent to become the
/// defending player. Instead, all the attacking player’s opponents are defending players during the
/// combat phase.
///
/// Choosing a planeswalker or battle is not modelled either.
#[must_use]
pub fn mobilize(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.181/mobilize");

#[must_use]
pub(crate) fn warrior_token() -> logic::CardDefinition {
    cards::token([RED]).creature(pt!(1, 1)).subtype(WARRIOR).with_enter_tapped()
}

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(ATTACK), |attack| {
        let defender = attack.player();
        creates(n, warrior_token).then(move |created| {
            attack_with(created.tokens(), defender)
                & delayed(at(the_next(END_STEP), move |_| {
                    sacrifice_objects(created.tokens())
                }))
        })
    })]
}
