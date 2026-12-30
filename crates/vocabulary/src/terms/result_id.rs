use crate::terms;
use derive_more::Deref;

/// The name of a result read from an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct ResultId(pub &'static str);

impl<'de> serde::Deserialize<'de> for ResultId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self(terms::deserialize_name::deserialize_name(
            deserializer,
        )?))
    }
}
