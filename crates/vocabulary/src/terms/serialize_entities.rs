use bevy::prelude::Entity;
use serde::ser::SerializeSeq;

pub fn serialize_entities<S>(entities: &[Entity], serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let mut list = serializer.serialize_seq(Some(entities.len()))?;
    for entity in entities {
        list.serialize_element(&entity.to_bits())?;
    }
    list.end()
}
