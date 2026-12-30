use crate::terms;
use derive_more::Deref;

/// The name of a definition a card can refer to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct DefinitionId(pub &'static str);

impl<'de> serde::Deserialize<'de> for DefinitionId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self(terms::deserialize_name::deserialize_name(
            deserializer,
        )?))
    }
}
