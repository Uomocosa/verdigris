use crate::terms;
use derive_more::Deref;

/// The name of a choice a player is asked to make.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct ChoiceId(pub &'static str);

impl<'de> serde::Deserialize<'de> for ChoiceId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self(terms::deserialize_name::deserialize_name(
            deserializer,
        )?))
    }
}
