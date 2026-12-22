use bevy::prelude::Entity;

use crate::actions;
use crate::players;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberChoice {
    pub player: players::PlayerId,
    pub source: Entity,
    pub maximum: u32,
}

impl NumberChoice {
    #[must_use]
    pub fn choices(&self) -> Vec<(actions::Action, rules::Legality)> {
        let values = 0..=self.maximum;
        values.map(|value| (actions::Action::ChooseNumber(value), rules::Legality::Legal)).collect()
    }

    pub const fn check(&self, picked: u32) -> Result<(), actions::ChoiceWhy> {
        if picked > self.maximum {
            Err(actions::ChoiceWhy::TooMany { max: self.maximum })
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::actions;
    use crate::rules;
    use crate::testing::*;

    use super::NumberChoice;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let choice = NumberChoice {
            player: p1.id,
            source: Entity::PLACEHOLDER,
            maximum: 4,
        };
        assert_eq!(choice.check(0), Ok(()));
        assert_eq!(choice.check(4), Ok(()));
        assert_eq!(
            choice.choices(),
            (0..=4)
                .map(|value| (actions::Action::ChooseNumber(value), rules::Legality::Legal))
                .collect::<Vec<_>>()
        );
        assert_eq!(choice.check(5), Err(actions::ChoiceWhy::TooMany { max: 4 }));
        assert!(game.player(p1).cards_in(HAND).has_no(GRIZZLY_BEARS));
    }
}
