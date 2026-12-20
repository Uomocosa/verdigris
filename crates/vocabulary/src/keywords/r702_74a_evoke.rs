use crate::prelude::*;

/// 702.74a
///
/// Evoke represents two abilities: a static ability that functions in any zone from which the card
/// with evoke can be cast and a triggered ability that functions on the battlefield. “Evoke
/// [cost]” means “You may cast this card by paying [cost] rather than paying its mana cost” and
/// “When this permanent enters, if its evoke cost was paid, its controller sacrifices it.” Casting
/// a spell for its evoke cost follows the rules for paying alternative costs in rules 601.2b and
/// 601.2f–h.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand): its
/// mana part locks in at 601.2f like any mana cost. “You may pay” is the caster's yes/no pick
/// while casting, asked by `r601_2c_targets`. The battlefield ability is an intervening-if
/// (603.4) on the paid marker, read back from `CastWithAlternativeCost` via
/// `PaidAlternativeCost` (the squad shape, 702.157a).
///
/// An announced `CastForm::Alternative(702.74a/evoke)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[must_use]
pub fn evoke(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost::mana_only(ID, mana, terms::ZoneName::Hand),
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.74a/evoke");

fn abilities() -> Vec<terms::Modification> {
    modifications![when(
        THIS.provided(ENTER).if_(logic::Condition::PaidAlternativeCost(ID).of(THIS)),
        |_| sacrifice_object(THIS)
    )]
}
