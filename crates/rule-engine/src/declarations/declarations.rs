use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::GameToBeDeleted;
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
        game: &GameToBeDeleted,
        player: players::PlayerId,
        attackers: &[Entity],
    ) -> Result<(), Vec<actions::DeclarationWhy>> {
    }

    #[must_use]
    pub fn validate_attackers_in_bands(
        answers: &datalog::Answers,
        game: &GameToBeDeleted,
        player: players::PlayerId,
        attackers: &[Entity],
        bands: &[Vec<Entity>],
    ) -> Result<(), Vec<actions::DeclarationWhy>> {
    }

    #[must_use]
    pub fn validate_blockers(
        answers: &datalog::Answers,
        game: &GameToBeDeleted,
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
        failures: &mut datalog::TranslationFailures,
        whys: &mut Vec<actions::DeclarationWhy>,
    ) {
    }

    #[must_use]
    pub(crate) fn can_block_something(
        answers: &datalog::Answers,
        player: players::PlayerId,
        blocker: Entity,
        failures: &mut datalog::TranslationFailures,
    ) -> bool {
    }
}

// no test_usage necessary
