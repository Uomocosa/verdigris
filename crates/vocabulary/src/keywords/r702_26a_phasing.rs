use crate::prelude::*;

/// 702.26a
///
/// Phasing is a static ability that modifies the rules of the untap step. During each player’s
/// untap step, before the active player untaps permanents, all phased-in permanents with phasing
/// that player controls “phase out.” Simultaneously, all phased-out permanents that had phased out
/// under that player’s control “phase in.”
///
/// # Notes
///
/// The phase-out half is the turn-based action below (`turn_based`, 703.4a: “Immediately after
/// the untap step begins, all phased-in permanents with phasing that the active player controls
/// phase out”); the rule that owns that moment, 502.1 in
/// `rule-engine/__comprehensive_rules__/r502_1_phasing.rs`, performs it. The phase-in half is
/// not part of this keyword: it applies to every phased-out permanent, with or without phasing,
/// so it stays in 502.1. 702.26b-p are the rules of the phasing action, not additional abilities
/// of the keyword.
#[keyword("702.26/phasing", redundant)]
pub fn phasing() -> logic::Keyword {
    turn_based(beginning_of(UNTAP).of(YOU), phase_out(THIS))
}
