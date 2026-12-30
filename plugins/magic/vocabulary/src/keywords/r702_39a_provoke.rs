use crate::prelude::*;

/// 702.39a
///
/// Provoke is a triggered ability. “Provoke” means “Whenever this creature attacks, you
/// may choose to have target creature defending player controls block this creature this
/// combat if able. If you do, untap that creature.”
///
/// # Restates
///
/// 702.39b If a creature has multiple instances of provoke, each triggers separately.
///
/// # Notes
///
/// “Block this creature this combat if able” is the 509.1c requirement naming this
/// creature (`MustBlock { attacker: THIS }` on `DeclareBlocker`) lasting until end of
/// combat, applied to the chosen creature; the effect performer substitutes `THIS` with
/// the attacking creature, and `validate_blockers` rejects any declaration that does not
/// have the chosen creature block it while it could. “if you do, untap that creature” is
/// its follow-up in the same optional effect.
#[keyword("702.39/provoke")]
pub fn provoke() -> logic::Keyword {
    whenever(THIS.provided(ATTACK), |_| {
        let victim = target(1, creature() & controlled_by(DEFENDING_PLAYER));
        YOU.may(victim.clone().must_block_this(THIS).until_end_of_combat() & victim.untap())
    })
}
