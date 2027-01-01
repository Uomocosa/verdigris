use bevy::prelude::Entity;

use crate::ObjectSnapshot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    entity: Entity,
    toughness_value: Option<i32>,
    loyalty_value: Option<u32>,
    tapped_value: bool,
}

impl Object {
    #[must_use]
    pub fn new(snapshot: &ObjectSnapshot) -> Self {
        Self {
            entity: Entity::from_bits(u64::from(snapshot.handle)),
            toughness_value: snapshot.toughness,
            loyalty_value: snapshot.loyalty,
            tapped_value: snapshot.tapped,
        }
    }
}

#[rustfmt::skip]
impl Object {
    #[must_use] pub const fn entity(&self) -> Entity { self.entity }

    #[must_use] pub const fn tapped(&self) -> bool { self.tapped_value }
}

impl Object {
    #[must_use]
    pub const fn toughness(&self) -> i32 {
        match self.toughness_value {
            Some(value) => value,
            None => i32::MAX,
        }
    }

    #[must_use]
    pub const fn loyalty(&self) -> u32 {
        match self.loyalty_value {
            Some(value) => value,
            None => u32::MAX,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::Object;
    use crate::ObjectSnapshot;

    #[test]
    fn test_usage() {
        let bears = Object::new(&ObjectSnapshot {
            handle: 10,
            names: Vec::new(),
            controller: 1,
            toughness: Some(0),
            loyalty: None,
            world_since: None,
            tapped: true,
        });
        assert_eq!(bears.entity(), Entity::from_bits(10));
        assert!(bears.toughness() <= 0);
        assert!(bears.tapped());
        assert!(bears.loyalty() > 0, "no loyalty never satisfies == 0");
    }
}
