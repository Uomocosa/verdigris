use crate::prelude::*;

/// 702.117a
///
/// Surge is a static ability that functions while the spell with surge is on the stack. “Surge
/// [cost]” means “You may pay [cost] rather than pay this spell’s mana cost as you cast this spell
/// if you or one of your teammates has cast another spell this turn.” Casting a spell for its
/// surge cost follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand): its
/// mana part locks in at 601.2f like any mana cost, and its `condition` must hold for the cost
/// to be offered at all. There are no teams yet, so “you or one of your teammates” is “you”
/// until teams exist. “You may pay” is the caster's yes/no pick while casting, asked by
/// `r601_2c_targets`.
///
/// An announced `CastForm::Alternative(702.117a/surge)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e), so an announced surge cast whose condition is false is refused
/// before the card moves. A `CastForm::Normal` cast from hand is still put the “you may
/// pay” question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[must_use]
pub fn surge(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: Vec::new(),
            condition: Some(you_cast_another_spell_this_turn()),
            from: terms::ZoneName::Hand,
            to_graveyard_if_not_cast: false,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.117a/surge");

/// "you … has cast another spell this turn" (702.117a), resolved against the caster: the
/// history count for a `Cast` candidate includes this spell's own cast, so “another” is a
/// count of at least 2 (the same shape as Rule of Law's second-spell restriction). Teammates
/// are not counted: there are no teams yet (see `# Notes`).
fn you_cast_another_spell_this_turn() -> logic::Condition {
    happened(cast_by(YOU).count().is(terms::Value(2).or_more())).this_turn()
}

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}
