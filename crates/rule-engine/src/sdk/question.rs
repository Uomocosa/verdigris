use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use derive_more::Deref;

use crate::sdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Question(pub u32);

impl Question {
    #[must_use]
    pub const fn choose(count: u32) -> Self {
        Self(count)
    }
}

#[atomic_delegates]
impl Question {
    #[must_use]
    pub fn from_each(self, groups: &[Vec<Entity>]) -> sdk::GroupsQuestion {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::sdk::{GroupsQuestion, Question};

    #[test]
    fn test_usage() {
        let groups = vec![vec![Entity::PLACEHOLDER]];
        assert_eq!(
            Question::choose(1).from_each(&groups),
            GroupsQuestion {
                count: 1,
                groups: groups.clone(),
            }
        );
        assert_eq!(crate::sdk::choose(2), Question(2));
    }
}
