use crate::logic::entity_component::EntityComponent;
use crate::terms;
use std::collections::BTreeSet;

use bevy::prelude::{Component, Entity};

/// The creatures blocking a creature, stored on the blocked creature.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub enum BlockedBy {
    One(Entity),
    Many(BTreeSet<Entity>),
}

impl BlockedBy {
    #[must_use]
    pub fn from_blockers(blockers: BTreeSet<Entity>) -> Option<Self> {
        let first = blockers.iter().next().copied()?;
        if blockers.len() == 1 {
            Some(Self::One(first))
        } else {
            Some(Self::Many(blockers))
        }
    }
}

#[rustfmt::skip]
impl EntityComponent for BlockedBy {
    const ID: terms::ComponentId = terms::ComponentId("blocked_by");
    fn targets(&self) -> Vec<Entity> { self.blockers() }
}

impl BlockedBy {
    #[must_use]
    pub fn blockers(&self) -> Vec<Entity> {
        match self {
            Self::One(blocker) => vec![*blocker],
            Self::Many(blockers) => blockers.iter().copied().collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::entity_component::EntityComponent;

    use std::collections::BTreeSet;

    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let first = Entity::from_raw_u32(1).unwrap();
        let second = Entity::from_raw_u32(2).unwrap();
        let one = logic::BlockedBy::from_blockers(BTreeSet::from([first])).unwrap();
        assert_eq!(one.blockers(), vec![first]);
        assert_eq!(one.targets(), vec![first]);
        let many = logic::BlockedBy::from_blockers(BTreeSet::from([first, second])).unwrap();
        assert_eq!(many.blockers().len(), 2);
        assert!(many.blockers().contains(&first) && many.blockers().contains(&second));
        assert_eq!(many.targets(), many.blockers());
        assert!(logic::BlockedBy::from_blockers(BTreeSet::new()).is_none());
    }
}
