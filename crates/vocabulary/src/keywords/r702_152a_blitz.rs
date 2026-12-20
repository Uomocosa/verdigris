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
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand): its
/// mana part locks in at 601.2f like any mana cost. “You may pay” is the caster's yes/no pick
/// while casting, asked by `r601_2c_targets`. Haste and the dies draw are battlefield abilities
/// read back from `CastWithAlternativeCost` via `PaidAlternativeCost`: haste is a static ability
/// that applies as long as the paid marker reads back true
/// (`this().gain(haste()).as_long_as(..)`, the bloodscent-hound shape), as 702.152a reads, and
/// the draw is an intervening-if (603.4) dies trigger (700.4).
///
/// Deviation: the delayed triggered ability is created by an intervening-if triggered ability
/// on entering resolving, where 702.152a makes it a static ability on the stack: “If this
/// spell’s blitz cost was paid, sacrifice the permanent this spell becomes at the beginning of
/// the next end step.” As a stack static (603.7g) the delayed trigger would be created as the
/// spell resolves; here, countering the entering trigger prevents the delayed trigger from ever
/// being created. Multiple instances of blitz share this one keyword id, so each instance reads
/// the payments for blitz (702.152b, under `# Restates` above) instead of only its own payments.
///
/// An announced `CastForm::Alternative(702.152a/blitz)` (601.2b “the player announces their
/// intentions to pay any or all of those costs”) is recorded on the spell in `r601_2a`
/// and taken exactly in `r601_2c` without asking again; legality is judged in that
/// form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the
/// cast begins.
#[must_use]
pub fn blitz(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost::mana_only(ID, mana, terms::ZoneName::Hand),
        |_alternative_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.152a/blitz");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        this().gain(haste()).as_long_as(logic::Condition::PaidAlternativeCost(ID).of(THIS)),
        when(
            THIS.provided(ENTER).if_(logic::Condition::PaidAlternativeCost(ID).of(THIS)),
            |_| delayed(at(the_next(END_STEP), |_| sacrifice_object(THIS)))
        ),
        when(
            THIS.provided(DIE).if_(logic::Condition::PaidAlternativeCost(ID).of(THIS)),
            |_| draw(1)
        ),
    ]
}
