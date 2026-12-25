use bevy::prelude::Component;
use derive_more::Deref;

/// 702.82b: “It devoured” refers to the creatures sacrificed as the permanent entered. The number
/// is what the permanent's abilities that refer to “the number of creatures it devoured” read.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Devoured(pub u32);

#[cfg(test)]
mod tests {
    use super::Devoured;

    #[test]
    fn test_usage() {
        assert_eq!(*Devoured(2), 2);
    }
}
