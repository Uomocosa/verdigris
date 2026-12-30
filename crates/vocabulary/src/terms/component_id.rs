use derive_more::Deref;

/// The name of a component a condition can ask about.
///
/// `has::<Tapped>()` / `points_to::<Controller>(YOU)` name a component by
/// this id, stated next to the component (see `logic::ComponentIdentity`):
/// card data holds only this name, never a type or a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct ComponentId(pub &'static str);
