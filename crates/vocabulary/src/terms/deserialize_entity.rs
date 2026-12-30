use bevy::prelude::Entity;

pub fn deserialize_entity<'de, D>(deserializer: D) -> Result<Entity, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let bits = <u64 as serde::Deserialize>::deserialize(deserializer)?;
    Entity::try_from_bits(bits).ok_or_else(|| serde::de::Error::custom("invalid entity"))
}
