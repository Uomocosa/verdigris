use bevy::prelude::Entity;

use crate::terms;

pub fn deserialize_entities<'de, D>(deserializer: D) -> Result<Vec<Entity>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let bits = <Vec<u64> as serde::Deserialize>::deserialize(deserializer)?;
    bits.into_iter()
        .map(|bit| {
            if terms::deserialize_entity::real_entity_refused(bit) {
                terms::deserialize_entity::note_real_entity_refused(bit);
                return Err(serde::de::Error::custom(format!(
                    "card data named a real entity ({bit}); real entities are refused while reading plugin cards"
                )));
            }
            Entity::try_from_bits(bit).ok_or_else(|| serde::de::Error::custom("invalid entity"))
        })
        .collect()
}
