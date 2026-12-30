use crate::logic;

/// 500.1.
///
/// A turn consists of five phases, in this order: beginning, precombat main, combat, postcombat
/// main, and ending. Each of these phases takes place every turn, even if nothing happens during
/// the phase. The beginning, combat, and ending phases are further broken down into steps, which
/// proceed in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Step {
    Untap,
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningOfCombat,
    DeclareAttackers,
    DeclareBlockers,
    CombatDamage,
    SecondCombatDamage,
    EndOfCombat,
    PostcombatMain,
    End,
    Cleanup,
}

#[rustfmt::skip]
impl Step {
    #[must_use]
    pub fn begins_a_phase(self) -> bool { self.phase().steps().first() == Some(&self) }
}

impl Step {
    #[must_use]
    pub const fn phase(self) -> logic::Phase {
        match self {
            Self::Untap | Self::Upkeep | Self::Draw => logic::Phase::Beginning,
            Self::PrecombatMain => logic::Phase::PrecombatMain,
            Self::BeginningOfCombat
            | Self::DeclareAttackers
            | Self::DeclareBlockers
            | Self::CombatDamage
            | Self::SecondCombatDamage
            | Self::EndOfCombat => logic::Phase::Combat,
            Self::PostcombatMain => logic::Phase::PostcombatMain,
            Self::End | Self::Cleanup => logic::Phase::Ending,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::Step;

    #[test]
    fn test_usage() {
        let phases = [
            (Step::Untap, logic::Phase::Beginning),
            (Step::Upkeep, logic::Phase::Beginning),
            (Step::Draw, logic::Phase::Beginning),
            (Step::PrecombatMain, logic::Phase::PrecombatMain),
            (Step::BeginningOfCombat, logic::Phase::Combat),
            (Step::DeclareAttackers, logic::Phase::Combat),
            (Step::DeclareBlockers, logic::Phase::Combat),
            (Step::CombatDamage, logic::Phase::Combat),
            (Step::SecondCombatDamage, logic::Phase::Combat),
            (Step::EndOfCombat, logic::Phase::Combat),
            (Step::PostcombatMain, logic::Phase::PostcombatMain),
            (Step::End, logic::Phase::Ending),
            (Step::Cleanup, logic::Phase::Ending),
        ];

        for (step, phase) in phases {
            assert_eq!(step.phase(), phase);
        }
        assert!(Step::Untap.begins_a_phase());
        assert!(Step::PrecombatMain.begins_a_phase());
        assert!(Step::BeginningOfCombat.begins_a_phase());
        assert!(Step::PostcombatMain.begins_a_phase());
        assert!(Step::End.begins_a_phase());
        assert!(!Step::Upkeep.begins_a_phase());
        assert!(!Step::Draw.begins_a_phase());
        assert!(!Step::CombatDamage.begins_a_phase());
        assert!(!Step::SecondCombatDamage.begins_a_phase());
        assert!(!Step::EndOfCombat.begins_a_phase());
        assert!(!Step::Cleanup.begins_a_phase());
    }
}
