use crate::terms;
use derive_more::Deref;

/// The name of a component a condition can ask about.
///
/// `has::<Tapped>()` / `points_to::<Controller>(YOU)` name a component by
/// this id, stated next to the component (see `logic::ComponentIdentity`):
/// card data holds only this name, never a type or a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize)]
pub struct ComponentId(pub &'static str);

impl<'de> serde::Deserialize<'de> for ComponentId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(Self(terms::deserialize_name::deserialize_name(
            deserializer,
        )?))
    }
}
