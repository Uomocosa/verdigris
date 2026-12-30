use bevy::prelude::Entity;

pub fn deserialize_entities<'de, D>(deserializer: D) -> Result<Vec<Entity>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let bits = <Vec<u64> as serde::Deserialize>::deserialize(deserializer)?;
    bits.into_iter()
        .map(|bit| {
            Entity::try_from_bits(bit).ok_or_else(|| serde::de::Error::custom("invalid entity"))
        })
        .collect()
}
