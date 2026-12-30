use std::collections::BTreeMap;

use bevy::prelude::{Component, Entity};

use crate::logic::entity_component::EntityComponent;
use crate::terms;

/// 607.2a
///
/// If an object has an activated or triggered ability printed on it that instructs a player to
/// exile one or more cards and an ability printed on it that refers either to “the exiled cards” or
/// to cards “exiled with [this object],” these abilities are linked. The second ability refers only
/// to cards in the exile zone that were put there as a result of an instruction to exile them in
/// the first ability.
///
/// # Notes
///
/// The objects this object is linked to, by the designation of the link: the exiled card
/// keeps the link to the object that exiled it, and that object keeps the link to the
/// exiled card. A link is written when the first ability exiles the card, on the new
/// object the card becomes in exile (400.7).
#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkedObjects(pub BTreeMap<terms::Designation, Vec<Entity>>);

impl LinkedObjects {
    pub fn link(&mut self, designation: terms::Designation, to: Entity) -> bool {
        let Self(map) = self;
        let linked = map.entry(designation).or_default();
        if linked.contains(&to) {
            false
        } else {
            linked.push(to);
            true
        }
    }

    #[must_use]
    pub fn linked(&self, designation: terms::Designation) -> &[Entity] {
        let Self(map) = self;
        map.get(&designation).map_or(&[], Vec::as_slice)
    }
}

impl EntityComponent for LinkedObjects {
    const ID: terms::ComponentId = terms::ComponentId("linked_objects");
    fn targets(&self) -> Vec<Entity> {
        let Self(map) = self;
        map.values().flatten().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::EXILED;

    use super::LinkedObjects;

    #[test]
    fn test_usage() {
        let bears = Entity::from_raw_u32(1).unwrap();
        let journey = Entity::from_raw_u32(2).unwrap();
        let mut linked = LinkedObjects::default();
        assert!(linked.link(EXILED, bears));
        assert!(!linked.link(EXILED, bears));
        assert_eq!(linked.linked(EXILED), [bears]);
        assert_eq!(linked.linked(crate::RENOWNED), []);
        assert_eq!(super::EntityComponent::targets(&linked), vec![bears]);
        assert!(linked.link(EXILED, journey));
        assert_eq!(linked.linked(EXILED), [bears, journey]);
    }
}
