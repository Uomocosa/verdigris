use bevy::prelude::Entity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Object {
    entity: Entity,
    toughness_value: Option<i32>,
    tapped_value: bool,
}

impl Object {
    #[must_use]
    pub const fn new(entity: Entity, toughness_value: Option<i32>, tapped_value: bool) -> Self {
        Self {
            entity,
            toughness_value,
            tapped_value,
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
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::object::Object;

    #[test]
    fn test_usage() {
        let bears = Object::new(Entity::from_bits(10), Some(0), true);
        assert_eq!(bears.entity(), Entity::from_bits(10));
        assert!(bears.toughness() <= 0);
        assert!(bears.tapped());
        let land = Object::new(Entity::from_bits(11), None, false);
        assert!(land.toughness() > 0, "a non-creature never satisfies <= 0");
        assert!(!land.tapped());
    }
}
