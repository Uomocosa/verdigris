use crate::prelude::*;

/// 702.109a
///
/// Dash represents three abilities: two static abilities that function while the card with dash
/// is on the stack, one of which may create a delayed triggered ability, and a static ability
/// that functions while the object with dash is on the battlefield. “Dash [cost]” means “You may
/// cast this card by paying [cost] rather than its mana cost,” “If this spell’s dash cost was
/// paid, return the permanent this spell becomes to its owner’s hand at the beginning of the next
/// end step,” and “As long as this permanent’s dash cost was paid, it has haste.” Casting a spell
/// for its dash cost follows the rules for paying alternative costs in rules 601.2b and
/// 601.2f–h.
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::Cost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost. Because it is an ability, the casting
/// rules read it as layered (613.1f), so a granted dash is offered like a printed one.
/// “You may pay” is the caster's yes/no pick
/// while casting, asked by `r601_2c_targets`. Haste is a static ability that applies as long as
/// the paid marker reads back true (`THIS.has(haste()).as_long_as(..)`, the bloodscent-hound
/// shape), as 702.109a reads.
///
/// The delayed triggered ability is created as the permanent enters, not by an enters
/// trigger: `as_enters(delayed(..)).if_(..)` is a replacement effect on the move to the
/// battlefield (614.1c shape; 603.7a: created as the result of a replacement effect being
/// applied) whose follow-up on the new object (400.7j) creates the delayed trigger, so
/// nothing goes on the stack as the permanent enters and it cannot be responded to or
/// countered there. The delayed trigger itself still uses the stack at the next end step.
/// “If this spell’s dash cost was paid, return the permanent this spell becomes to its
/// owner’s hand at the beginning of the next end step.”
///
/// An announced `CastForm::Alternative(702.109a/dash, 0)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[keyword("702.109a/dash")]
pub fn dash(cost: logic::Mana) -> logic::Keyword {
    YOU.may(pay(cost)).rather_than(MANA_COST);
    THIS.has(haste()).as_long_as(card_text::cost(ID).was_paid());
    as_enters(delayed(at(the_next(END_STEP), |_| {
        put(THIS).from(BATTLEFIELD).into(HAND.of(OWNER))
    })))
    .if_(card_text::cost(ID).was_paid())
}
