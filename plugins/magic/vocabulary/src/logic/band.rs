use crate::logic::entity_component::EntityComponent;
use crate::terms;
use std::collections::BTreeSet;

use bevy::prelude::{Component, Entity};

/// The creatures in the same attacking band as this creature (702.22c), itself included,
/// stored on each creature in the band.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Band {
    pub creatures: BTreeSet<Entity>,
}

#[rustfmt::skip]
impl Band {
    #[must_use]
    pub fn from_members(members: BTreeSet<Entity>) -> Option<Self> { (members.len() >= 2).then_some(Self { creatures: members }) }

    #[must_use]
    pub fn members(&self) -> Vec<Entity> { self.creatures.iter().copied().collect() }

    #[must_use]
    pub fn others(&self, this: Entity) -> Vec<Entity> { self.creatures.iter().copied().filter(|member| *member != this).collect() }
}

#[rustfmt::skip]
impl EntityComponent for Band {
    const ID: terms::ComponentId = terms::ComponentId("band");
    fn targets(&self) -> Vec<Entity> { self.members() }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::entity_component::EntityComponent;

    use std::collections::BTreeSet;

    use bevy::prelude::Entity;

    use super::Band;

    #[test]
    fn test_usage() {
        let first = Entity::from_raw_u32(1).unwrap();
        let second = Entity::from_raw_u32(2).unwrap();
        let band = Band::from_members(BTreeSet::from([first, second])).unwrap();
        assert_eq!(band.members().len(), 2);
        assert!(band.members().contains(&first) && band.members().contains(&second));
        assert_eq!(band.others(first), vec![second]);
        assert_eq!(band.targets(), band.members());
        assert!(Band::from_members(BTreeSet::from([first])).is_none());
        assert_eq!(
            logic::Band::from_members(BTreeSet::from([first, second])),
            Some(band)
        );
    }
}
