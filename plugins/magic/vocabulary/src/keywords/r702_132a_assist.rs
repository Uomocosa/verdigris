use crate::prelude::*;

/// 702.132a
///
/// Assist is a static ability that modifies the rules of paying for the spell with assist (see
/// rules 601.2g-h). If the total cost to cast a spell with assist includes a generic mana
/// component, before you activate mana abilities while casting it, you may choose another
/// player. That player has a chance to activate mana abilities. Once that player chooses not to
/// activate any more mana abilities, you have a chance to activate mana abilities. Before you
/// begin to pay the total cost of the spell, the player you chose may pay for any amount of the
/// generic mana in the spell’s total cost.
///
/// # Notes
///
/// Assist is not a cost reduction: it is a payment option from a player the caster chooses.
/// The line below writes that option (`THIS.may_pay(GENERIC).by(another_player())`), and the
/// casting rules read what is written (`CardDefinition::may_pay_generic_by`, a
/// `Modification::MayPayBy` with the generic symbol), never this keyword’s id, once 601.2f has
/// locked the total in. The engine asks the amount the chosen player will pay when that player
/// is asked, before the caster pays the rest; the chosen player may still activate mana
/// abilities (605.3a, as extended by 702.132a's chance) before answering; 605.3a's Datalog
/// activation legality is not asked for that player (it has no priority fact for them), while
/// its tapped and controller checks still apply. No payment picks (delve, convoke, improvise)
/// are asked for a spell with assist: 601.2f asks the assist choice instead, so a spell with
/// both assist and one of those keywords would pay through assist alone and never be asked its
/// picks. No assist card in the pool has one of those keywords (Scryfall search
/// `keyword:assist game:paper -is:funny`, 16 cards, checked 2026-12-22). The caster activating
/// a mana ability before choosing an assisting player pays at once under 601.2g, so the order
/// of the two chances (702.132a: the chosen player's first) is not modelled in that case.
/// “Another player” (702.132a) is every player but the caster, which is what the written
/// filter resolves to; 102.3’s narrower team meaning of “opponent” is not used. Assist granted
/// to a spell is not read: the reader above reads the definition’s own keywords, so a spell
/// that gains assist from another effect gets no assist choice. No card in the pool grants
/// assist (the only `assist()` call sites are Charging Binox and the keyword sample).
#[keyword("702.132a/assist")]
pub fn assist() -> logic::Keyword {
    THIS.may_pay(GENERIC).by(another_player())
}
