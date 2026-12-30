use atomic_delegate_macros::atomic_delegates;

use crate::CHOOSE_TARGETS;
use crate::LEGEND;
use crate::MAY;
use crate::actions;
use crate::datalog;
use crate::players;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Pick(actions::PickChoice),
    CombatDamage(actions::CombatDamageChoice),
    Replacement(actions::ReplacementChoice),
    Modes(actions::ModeChoice),
    Number(actions::NumberChoice),
}

#[atomic_delegates]
impl Choice {
    #[must_use]
    pub(crate) fn first_queued(queue: &actions::AskQueue) -> Option<Self> {}
}

#[rustfmt::skip]
impl Choice {
    #[must_use]
    pub fn is_may(&self) -> bool { matches!(self, Self::Pick(choice) if choice.id == MAY) }
}

impl Choice {
    #[must_use]
    pub fn is_found_by_a_state_based_check(&self) -> bool {
        match self {
            Self::Pick(choice) => choice.id == LEGEND,
            Self::Number(_) => true,
            Self::CombatDamage(_) | Self::Replacement(_) | Self::Modes(_) => false,
        }
    }

    #[must_use]
    pub const fn player(&self) -> players::PlayerId {
        match self {
            Self::Pick(choice) => choice.player,
            Self::CombatDamage(choice) => choice.player,
            Self::Replacement(choice) => choice.player,
            Self::Modes(choice) => choice.player,
            Self::Number(choice) => choice.player,
        }
    }
}

#[atomic_delegates]
impl Choice {
    #[must_use]
    pub fn accepts(&self, answers: &datalog::Answers, answer: &actions::Action) -> bool {}

    #[must_use]
    pub fn rejection(
        &self,
        answers: &datalog::Answers,
        player: players::PlayerId,
        answer: &actions::Action,
    ) -> Option<actions::Rejected> {
    }
}

impl Choice {
    #[must_use]
    pub(crate) fn blocks_priority(&self) -> bool {
        match self {
            Self::Pick(choice) => choice.id != CHOOSE_TARGETS,
            Self::CombatDamage(_) | Self::Replacement(_) | Self::Modes(_) | Self::Number(_) => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::BATTLEFIELD;
    use crate::CHOOSE_TARGETS;
    use crate::HAND;
    use crate::LEGEND;
    use crate::MAY;
    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::players;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let choice = actions::Choice::Pick(actions::PickChoice {
            id: MAY,
            player: p1.id,
            source: None,
            among: actions::Candidates::Fixed(BTreeSet::new()),
            count: actions::Count::up_to(0),
            ordered: false,
        });
        assert_eq!(choice.player(), p1.id);
        assert!(game.player(p1).cards_in(HAND).has_no(GRIZZLY_BEARS));
    }

    #[test]
    fn every_choice_names_its_player() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let chooser = p1.id;
        let event = rules::EventId("may");
        let choices = [
            actions::Choice::Pick(actions::PickChoice {
                id: CHOOSE_TARGETS,
                player: chooser,
                source: Some(first),
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::exactly(1),
                ordered: false,
            }),
            actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId(*event),
                player: chooser,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::up_to(1),
                ordered: false,
            }),
            actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId("701.9b/discard"),
                player: chooser,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::exactly(1),
                ordered: false,
            }),
            actions::Choice::CombatDamage(actions::CombatDamageChoice {
                player: chooser,
                needed: Vec::new(),
            }),
            actions::Choice::Replacement(actions::ReplacementChoice {
                player: chooser,
                options: vec![rules::ReplacementOutcome::Replaced(rules::Then::Effects(
                    Vec::new(),
                ))],
            }),
            actions::Choice::Pick(actions::PickChoice {
                id: ORDER_TRIGGERS,
                player: chooser,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::exactly(1),
                ordered: true,
            }),
            actions::Choice::Pick(actions::PickChoice {
                id: LEGEND,
                player: chooser,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::exactly(1),
                ordered: false,
            }),
        ];
        let answered_by: Vec<players::PlayerId> =
            choices.iter().map(actions::Choice::player).collect();
        assert_eq!(
            answered_by,
            [
                chooser, chooser, chooser, chooser, chooser, chooser, chooser,
            ]
        );
    }

    #[test]
    fn only_the_shared_may_choice_is_a_may() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let may = actions::Choice::Pick(actions::PickChoice {
            id: MAY,
            player: p1.id,
            source: None,
            among: actions::Candidates::Fixed(BTreeSet::from([first])),
            count: actions::Count::up_to(1),
            ordered: false,
        });
        let discard = actions::Choice::Pick(actions::PickChoice {
            id: actions::ChoiceId("701.9b/discard"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Fixed(BTreeSet::from([first])),
            count: actions::Count::exactly(1),
            ordered: false,
        });
        assert!(may.is_may());
        assert!(!discard.is_may());
    }
}
