use crate::prelude::*;

/// 702.152a
///
/// Blitz represents three abilities: two static abilities that function while the card with blitz
/// is on the stack, one of which may create a delayed triggered ability, and a static ability
/// that functions while the object with blitz is on the battlefield. “Blitz [cost]” means “You may
/// cast this card by paying [cost] rather than its mana cost,” “If this spell’s blitz cost was
/// paid, sacrifice the permanent this spell becomes at the beginning of the next end step,” and
/// “As long as this permanent’s blitz cost was paid, it has haste and ‘When this permanent is put
/// into a graveyard from the battlefield, draw a card.’” Casting a spell for its blitz cost
/// follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Restates
///
/// 702.152b If a spell has multiple instances of blitz, only one may be used to cast that spell.
/// If a permanent has multiple instances of blitz, each one refers only to payments made for that
/// blitz ability as the spell was cast, not to any payments made for other instances of blitz.
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::Cost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost. Because it is an ability, the casting
/// rules read it as layered (613.1f), so a granted blitz is offered like a printed one.
/// “You may pay” is the caster's yes/no pick
/// while casting, asked by `r601_2c_targets`. Haste and the dies draw are battlefield abilities
/// read back from `CastWithAlternativeCost` via `PaidAlternativeCost`: haste is a static ability
/// that applies as long as the paid marker reads back true
/// (`THIS.has(haste()).as_long_as(..)`, the bloodscent-hound shape), as 702.152a reads, and
/// the draw is an intervening-if (603.4) dies trigger (700.4).
///
/// The delayed triggered ability is created as the permanent enters, not by an enters
/// trigger: `as_enters(delayed(..)).if_(..)` is a replacement effect on the move to the
/// battlefield (614.1c shape; 603.7a: created as the result of a replacement effect being
/// applied) whose follow-up on the new object (400.7j) creates the delayed trigger, so
/// nothing goes on the stack as the permanent enters and it cannot be responded to or
/// countered there. The delayed trigger itself still uses the stack at the next end step.
/// “If this spell’s blitz cost was paid, sacrifice the permanent this spell becomes at the
/// beginning of the next end step.” Each instance refers only to payments made for that
/// blitz ability
/// (702.152b, under `# Restates` above): the instance is stamped onto this keyword's
/// paid reads when the object's keyword list is expanded
/// (`Keyword::abilities_with_instance`), the paid marker records the chosen instance
/// (`CastForm::Alternative(id, instance)`), and only one instance may be used to cast
/// that spell (702.152b first sentence).
///
/// An announced `CastForm::Alternative(702.152a/blitz, 0)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[keyword("702.152a/blitz")]
pub fn blitz(cost: logic::Mana) -> logic::Keyword {
    YOU.may(pay(cost)).rather_than(MANA_COST);
    THIS.has(haste()).as_long_as(card_text::cost(ID).was_paid());
    as_enters(delayed(at(the_next(END_STEP), |_| sacrifice(THIS))))
        .if_(card_text::cost(ID).was_paid());
    when(
        THIS.provided(DIE).if_(card_text::cost(ID).was_paid()),
        |_| draw(1),
    )
}
