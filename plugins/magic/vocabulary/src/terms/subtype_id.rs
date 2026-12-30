use crate::terms;
use derive_more::Deref;

/// 205.3a
///
/// A card can have one or more subtypes printed on its type line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct SubtypeId(pub &'static str);

impl<'de> serde::Deserialize<'de> for SubtypeId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self(terms::deserialize_name::deserialize_name(
            deserializer,
        )?))
    }
}
