use crate::logic;

/// 500.1.
///
/// A turn consists of five phases, in this order: beginning, precombat main, combat, postcombat
/// main, and ending. Each of these phases takes place every turn, even if nothing happens during
/// the phase. The beginning, combat, and ending phases are further broken down into steps, which
/// proceed in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    Beginning,
    PrecombatMain,
    Combat,
    PostcombatMain,
    Ending,
}

impl Phase {
    #[must_use]
    pub const fn steps(self) -> &'static [logic::Step] {
        match self {
            Self::Beginning => &[logic::Step::Untap, logic::Step::Upkeep, logic::Step::Draw],
            Self::PrecombatMain => &[logic::Step::PrecombatMain],
            Self::Combat => &[
                logic::Step::BeginningOfCombat,
                logic::Step::DeclareAttackers,
                logic::Step::DeclareBlockers,
                logic::Step::CombatDamage,
                logic::Step::EndOfCombat,
            ],
            Self::PostcombatMain => &[logic::Step::PostcombatMain],
            Self::Ending => &[logic::Step::End, logic::Step::Cleanup],
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::Phase;

    #[test]
    fn test_usage() {
        assert_eq!(
            Phase::Beginning.steps(),
            &[logic::Step::Untap, logic::Step::Upkeep, logic::Step::Draw]
        );
        assert_eq!(Phase::PrecombatMain.steps(), &[logic::Step::PrecombatMain]);
        assert_eq!(
            Phase::Combat.steps(),
            &[
                logic::Step::BeginningOfCombat,
                logic::Step::DeclareAttackers,
                logic::Step::DeclareBlockers,
                logic::Step::CombatDamage,
                logic::Step::EndOfCombat,
            ]
        );
        assert_eq!(
            Phase::PostcombatMain.steps(),
            &[logic::Step::PostcombatMain]
        );
        assert_eq!(
            Phase::Ending.steps(),
            &[logic::Step::End, logic::Step::Cleanup]
        );
    }
}
