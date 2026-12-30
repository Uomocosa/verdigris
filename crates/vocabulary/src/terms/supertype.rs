/// 205.4a
///
/// An object can have one or more supertypes. A card’s supertypes are printed directly before its
/// card types. The supertypes are basic, legendary, ongoing, snow, and world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Supertype {
    Basic,
    Legendary,
    Ongoing,
    Snow,
    World,
}
