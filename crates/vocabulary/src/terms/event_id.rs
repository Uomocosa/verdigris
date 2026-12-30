use crate::terms;
use derive_more::Deref;

/// The name of a game event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct EventId(pub &'static str);

impl<'de> serde::Deserialize<'de> for EventId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self(terms::deserialize_name::deserialize_name(
            deserializer,
        )?))
    }
}

impl From<EventId> for frogmyr::Value {
    fn from(id: EventId) -> Self {
        Self::Sym(*id)
    }
}
