use crate::rules::prelude::*;

/// 602.5a A creature’s activated ability with the tap symbol ({T}) or the untap symbol ({Q}) in
/// its activation cost can’t be activated unless the creature has been under its controller’s
/// control since the start of their most recent turn. Ignore this rule for creatures with haste
/// (see rule 702.10).
///
/// # See also
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its
/// activation cost can’t be activated unless the creature has been under its controller’s
/// control continuously since their most recent turn began. A creature can’t attack unless it
/// has been under its controller’s control continuously since their most recent turn began.
/// This rule is informally called the “summoning sickness” rule.
///
/// 702.10c If a creature has haste, its controller can activate its activated abilities whose cost
/// includes the tap symbol or the untap symbol even if that creature hasn’t been controlled by that
/// player continuously since their most recent turn began. (See rule 302.6.)
pub fn r602_5a_activate_ability() -> Vec<rules::Restriction> {
    vec![
        forbid(
            Activate::PERMANENT.is::<cards::Creature>()
                & Activate::PERMANENT.is::<cards::SummoningSick>()
                & Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0)),
        )
        .citing(activate::SUMMONING_SICK),
    ]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use magic_vocabulary::logic::event::Event;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r602_5a_activate_ability();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, activate::SUMMONING_SICK);
        assert_eq!(
            restrictions[0].condition,
            !(Activate::PERMANENT.is::<cards::Creature>()
                & Activate::PERMANENT.is::<cards::SummoningSick>()
                & Activate::PERMANENT_SYMBOLS.is_amount(rules::greater_than(0)))
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Activate::ID, X, Y, activate::SUMMONING_SICK)
                <- candidate(Activate::ID, X, Y), has(X, creature), has(X, summoning_sick),
                   event_arg(permanent_symbols, A), A > 0,
                   !waived(Activate::ID, X, Y, activate::SUMMONING_SICK);
        ];
        assert_datalog!(r602_5a_activate_ability(), datalog_rules);
    }
}
