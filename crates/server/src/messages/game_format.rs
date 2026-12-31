use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameFormat {
    OneVsOne,
    CommanderOneVsOne,
}

impl GameFormat {
    #[must_use]
    pub const fn players(self) -> u32 {
        match self {
            Self::OneVsOne | Self::CommanderOneVsOne => 2,
        }
    }

    #[must_use]
    pub const fn starting_life(self) -> i32 {
        match self {
            Self::OneVsOne => 20,
            Self::CommanderOneVsOne => 40,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GameFormat;

    #[test]
    fn test_usage() {
        assert_eq!(GameFormat::OneVsOne.players(), 2);
        assert_eq!(GameFormat::OneVsOne.starting_life(), 20);
        assert_eq!(GameFormat::CommanderOneVsOne.players(), 2);
        assert_eq!(GameFormat::CommanderOneVsOne.starting_life(), 40);
    }
}
