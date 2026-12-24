use crate::terms;

/// A quality two objects can share: a color (CR 105.1) or a creature type (CR 205.3m).
/// Written as `sharing_a(COLOR)` or `sharing_a(CREATURE_TYPE)` in card text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SharedQuality {
    Color,
    CreatureType,
}

impl From<terms::CreatureType> for SharedQuality {
    fn from(_: terms::CreatureType) -> Self {
        Self::CreatureType
    }
}
