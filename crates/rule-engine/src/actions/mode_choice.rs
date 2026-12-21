use std::collections::BTreeSet;

use bevy::prelude::Entity;

use crate::actions;
use crate::players;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeChoice {
    pub player: players::PlayerId,
    pub source: Entity,
    pub legal: BTreeSet<usize>,
    pub total: usize,
    pub count: actions::Count,
}

#[rustfmt::skip]
impl ModeChoice {
    pub fn check(&self, picked: &[usize]) -> Result<(), actions::ChoiceWhy> { self.unlawful(picked).map_or_else(|| self.count_error(picked.len()), Err) }
}

impl ModeChoice {
    pub(crate) fn unlawful(&self, picked: &[usize]) -> Option<actions::ChoiceWhy> {
        let mut seen: BTreeSet<usize> = BTreeSet::new();
        picked.iter().find_map(|mode| {
            if !seen.insert(*mode) {
                Some(actions::ChoiceWhy::Duplicate)
            } else if self.legal.contains(mode) {
                None
            } else {
                Some(actions::ChoiceWhy::IllegalMode(*mode))
            }
        })
    }

    pub(crate) fn count_error(&self, chosen: usize) -> Result<(), actions::ChoiceWhy> {
        let chosen = u32::try_from(chosen).unwrap_or(u32::MAX);
        if chosen < self.count.min {
            Err(actions::ChoiceWhy::TooFew {
                min: self.count.min,
            })
        } else if chosen > self.count.max {
            Err(actions::ChoiceWhy::TooMany {
                max: self.count.max,
            })
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::actions;
    use crate::testing::*;

    use super::ModeChoice;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let spell = Entity::PLACEHOLDER;
        let choice = ModeChoice {
            player: p1.id,
            source: spell,
            legal: BTreeSet::from([0, 2]),
            total: 3,
            count: actions::Count::exactly(1),
        };
        assert_eq!(choice.check(&[0]), Ok(()));
        assert_eq!(choice.check(&[1]), Err(actions::ChoiceWhy::IllegalMode(1)));
        assert_eq!(choice.check(&[3]), Err(actions::ChoiceWhy::IllegalMode(3)));
        assert_eq!(choice.check(&[0, 0]), Err(actions::ChoiceWhy::Duplicate));
        assert_eq!(
            choice.check(&[]),
            Err(actions::ChoiceWhy::TooFew { min: 1 })
        );
        assert_eq!(
            choice.check(&[0, 2]),
            Err(actions::ChoiceWhy::TooMany { max: 1 })
        );
        assert!(game.player(p1).cards_in(HAND).has_no(GRIZZLY_BEARS));
    }
}
