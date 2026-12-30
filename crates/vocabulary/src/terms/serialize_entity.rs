use bevy::prelude::Entity;
use std::borrow::Borrow;

pub fn serialize_entity<S>(entity: &impl Borrow<Entity>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_u64(entity.borrow().to_bits())
}
