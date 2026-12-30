use bevy::prelude::Entity;

pub trait Except {
    #[must_use]
    fn except(self, kept: &[Entity]) -> Vec<Entity>;
}

impl Except for Vec<Vec<Entity>> {
    fn except(self, kept: &[Entity]) -> Vec<Entity> {
        self.into_iter().flatten().filter(|card| !kept.contains(card)).collect()
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use super::Except;

    #[test]
    fn test_usage() {
        let groups = vec![vec![Entity::from_bits(1), Entity::from_bits(2)]];
        assert_eq!(
            groups.except(&[Entity::from_bits(1)]),
            vec![Entity::from_bits(2)]
        );
    }
}
