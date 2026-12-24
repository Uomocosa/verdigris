use crate::prelude::*;

/// 702.173a
///
/// Freerunning is a static ability that functions on the stack. “Freerunning [cost]” means
/// “You may pay [cost] rather than pay this spell’s mana cost if a player was dealt combat
/// damage this turn by a creature that, at the time it dealt that damage, was an Assassin
/// creature or a commander under your control.” Casting a spell for its freerunning cost
/// follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand): its
/// mana part locks in at 601.2f like any mana cost, and its `condition` must hold for the cost
/// to be offered at all. “A player” is any player (no opponent restriction). “At the time it
/// dealt that damage” is answered from the snapshot recorded for that `DealDamage` event
/// (controller, card types and creature types, taken after state-based actions from last known
/// information), not from the source's current characteristics; see 608.2i. The snapshot is
/// taken in Cleanup, after state-based actions, so a change between the damage being dealt
/// and Cleanup — in particular a type or control change made by a resolving combat-damage
/// trigger while the source is still alive — can be misread against the words “at the time it
/// dealt that damage”.
///
/// Two further limits: the datalog solver cannot answer this condition at all (`ControlledBy` in
/// a happened subject is untranslatable, `mtds/solver/translate_subject_condition.rs`), so the
/// legality comes from the engine path until the solver joins the snapshot rows; and the engine
/// reads the default meaning of “combat damage” in history, so a card that widens that
/// definition is not seen against “a player was dealt combat damage this turn”.
///
/// “Or a commander under your control” is the second `happened` of the condition: the engine
/// records “is a commander” with the damage (`deal_damage_source_rows`, `Commander` row), so a
/// commander that died after dealing the damage still counts. The datalog solver does not read
/// that row: it cannot translate this condition at all (see above).
///
/// An announced `CastForm::Alternative(702.173a/freerunning)` (601.2b “the player announces
/// their intentions to pay any or all of those costs”) is recorded on the spell in
/// `r601_2a` and taken exactly in `r601_2c` without asking again; legality is judged in
/// that form (601.3e), so an announced freerunning cast whose condition is false is
/// refused before the card moves. A `CastForm::Normal` cast from hand is still put the
/// “you may pay” question in `r601_2c` as before, which differs from 601.2b’s announcement
/// as the cast begins.
#[must_use]
pub fn freerunning(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost {
            id: ID,
            mana,
            parts: Vec::new(),
            condition: Some(freerunning_condition()),
            from: terms::ZoneName::Hand,
            to_graveyard_if_not_cast: false,
        },
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.173a/freerunning");

/// 702.173a: a player was dealt combat damage this turn by a creature that, at the time it
/// dealt that damage, was an Assassin creature or a commander under your control.
fn freerunning_condition() -> logic::Condition {
    happened(
        (creature() & controlled_by(YOU) & subtype(ASSASSIN))
            .provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
    )
    .this_turn()
        | happened(
            (creature() & controlled_by(YOU) & commander())
                .provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
        )
        .this_turn()
}

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}
