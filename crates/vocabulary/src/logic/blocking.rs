use crate::logic::entity_component::EntityComponent;
use crate::terms;
use std::collections::BTreeSet;

use bevy::prelude::{Component, Entity};

/// The creatures a creature is blocking, stored on the blocking creature.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub enum Blocking {
    One(Entity),
    Many(BTreeSet<Entity>),
}

impl Blocking {
    #[must_use]
    pub fn from_attackers(attackers: BTreeSet<Entity>) -> Option<Self> {
        let first = attackers.iter().next().copied()?;
        if attackers.len() == 1 {
            Some(Self::One(first))
        } else {
            Some(Self::Many(attackers))
        }
    }
}

#[rustfmt::skip]
impl EntityComponent for Blocking {
    const ID: terms::ComponentId = terms::ComponentId("blocking");
    fn targets(&self) -> Vec<Entity> { self.attackers() }
}

impl Blocking {
    #[must_use]
    pub fn attackers(&self) -> Vec<Entity> {
        match self {
            Self::One(attacker) => vec![*attacker],
            Self::Many(attackers) => attackers.iter().copied().collect(),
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
        let one = logic::Blocking::from_attackers(BTreeSet::from([first])).unwrap();
        assert_eq!(one.attackers(), vec![first]);
        assert_eq!(one.targets(), vec![first]);
        let many = logic::Blocking::from_attackers(BTreeSet::from([first, second])).unwrap();
        assert_eq!(many.attackers().len(), 2);
        assert!(many.attackers().contains(&first) && many.attackers().contains(&second));
        assert_eq!(many.targets(), many.attackers());
        assert!(logic::Blocking::from_attackers(BTreeSet::new()).is_none());
    }
}
