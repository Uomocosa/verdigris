use bevy::prelude::Entity;

pub const fn hidden_id(entity: Entity) -> Entity {
    let mut mixed = entity.to_bits().wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^= mixed >> 31;
    Entity::from_bits(mixed | 0xFFFF_0000_0000_0000)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::CardSnapshot;

    use super::hidden_id;

    #[test]
    fn test_usage() {
        let hidden = hidden_id(Entity::from_bits(41));
        assert_ne!(hidden, Entity::from_bits(41));
        assert_eq!(hidden, CardSnapshot::hidden_id(Entity::from_bits(41)));
        assert_eq!(hidden.to_bits() >> 48, 0xFFFF);
    }
}
