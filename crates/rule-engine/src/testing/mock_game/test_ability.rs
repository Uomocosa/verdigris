use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::cards;
use crate::testing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestAbility {
    Activated {
        source: Entity,
    },
    ActivatedAt {
        source: Entity,
        ability: magic_vocabulary::terms::AbilityIndex,
    },
    Only {
        source: Entity,
    },
    Mana {
        source: Entity,
        produces: cards::ManaType,
    },
}

#[atomic_delegates]
impl TestAbility {
    #[must_use]
    pub fn activated_ability(
        self,
        game: &testing::MockGame,
    ) -> Option<magic_vocabulary::terms::AbilityIndex> {
    }
}

impl TestAbility {
    #[must_use]
    pub const fn source(self) -> Entity {
        match self {
            Self::Activated { source }
            | Self::ActivatedAt { source, .. }
            | Self::Only { source }
            | Self::Mana { source, .. } => source,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::testing;

    #[test]
    fn test_usage() {
        let ability = testing::TestAbility::Activated {
            source: Entity::PLACEHOLDER,
        };
        assert_eq!(ability.source(), Entity::PLACEHOLDER);
    }
}
