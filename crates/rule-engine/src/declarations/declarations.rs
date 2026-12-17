use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::Game;
use crate::actions;
use crate::datalog;
use crate::players;

#[derive(Debug, Clone, Copy)]
pub struct Declarations;

#[atomic_delegates]
impl Declarations {
    #[must_use]
    pub fn validate_attackers(
        answers: &datalog::Answers,
        game: &Game,
        player: players::PlayerId,
        attackers: &[Entity],
    ) -> Result<(), Vec<actions::DeclarationWhy>> {
    }

    #[must_use]
    pub fn validate_blockers(
        answers: &datalog::Answers,
        game: &Game,
        player: players::PlayerId,
        assignments: &[actions::BlockAssignment],
    ) -> Result<(), Vec<actions::DeclarationWhy>> {
    }
}

#[atomic_delegates]
impl Declarations {
    pub(crate) fn push_assignment_whys(
        answers: &datalog::Answers,
        player: players::PlayerId,
        assignments: &[actions::BlockAssignment],
        failure: &mut datalog::LegalityFailure,
        whys: &mut Vec<actions::DeclarationWhy>,
    ) {
    }

    #[must_use]
    pub(crate) fn can_block_something(
        answers: &datalog::Answers,
        player: players::PlayerId,
        blocker: Entity,
        failure: &mut datalog::LegalityFailure,
    ) -> bool {
    }
}

// no test_usage necessary
