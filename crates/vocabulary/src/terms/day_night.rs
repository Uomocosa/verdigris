use bevy::prelude::Resource;

/// 730.1.
///
/// Day and night are designations that the game itself can have. The game starts with
/// neither designation. “It becomes day” and “it becomes night” refer to the game gaining the
/// day or night designation. It can become day or night through the daybound and nightbound
/// keyword abilities (see rule 702.145). Other effects can also make it day or night. Once it
/// has become day or night, the game will have exactly one of those designations from that
/// point forward.
#[derive(
    Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum DayNight {
    /// The game starts with neither designation (730.1).
    #[default]
    Neither,
    Day,
    Night,
}

#[cfg(test)]
mod tests {
    use super::DayNight;

    #[test]
    fn test_usage() {
        assert_eq!(DayNight::default(), DayNight::Neither);
        assert_ne!(DayNight::Day, DayNight::Night);
    }
}
