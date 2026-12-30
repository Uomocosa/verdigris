use crate::terms;

/// The most modes a player may choose for a modal spell or ability (700.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ModeMax {
    Number(u32),
    All,
}

/// 700.2.
///
/// A spell or ability is modal if it has two or more options in a bulleted list preceded
/// by instructions for a player to choose a number of those options, such as “Choose one —.” Each
/// of those options is a mode. Modal cards printed prior to the Khans of Tarkir™ set didn’t use
/// bulleted lists for the modes; these cards have received errata in the Oracle card reference so
/// the modes do appear in a bulleted list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ModeCount {
    pub min: u32,
    pub max: terms::ModeMax,
}

impl ModeCount {
    /// “Choose one —” (700.2).
    #[must_use]
    pub const fn one() -> Self {
        Self {
            min: 1,
            max: terms::ModeMax::Number(1),
        }
    }

    /// “Choose one or both —” (700.2).
    #[must_use]
    pub const fn one_or_both() -> Self {
        Self {
            min: 1,
            max: terms::ModeMax::Number(2),
        }
    }

    /// “Choose one or more —” (700.2).
    #[must_use]
    pub const fn one_or_more() -> Self {
        Self {
            min: 1,
            max: terms::ModeMax::All,
        }
    }

    /// “Choose up to [n] —” (700.2).
    #[must_use]
    pub const fn up_to(count: u32) -> Self {
        Self {
            min: 0,
            max: terms::ModeMax::Number(count),
        }
    }

    /// “Choose [n] —” (700.2).
    #[must_use]
    pub const fn exactly(count: u32) -> Self {
        Self {
            min: count,
            max: terms::ModeMax::Number(count),
        }
    }

    /// The greatest number of modes that may be chosen from `total` modes (700.2).
    #[must_use]
    pub const fn resolved_max(self, total: u32) -> u32 {
        match self.max {
            terms::ModeMax::Number(count) => count,
            terms::ModeMax::All => total,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::ModeCount;

    #[test]
    fn test_usage() {
        assert_eq!(
            ModeCount::one(),
            ModeCount {
                min: 1,
                max: terms::ModeMax::Number(1)
            }
        );
        assert_eq!(ModeCount::one_or_both().resolved_max(2), 2);
        assert_eq!(ModeCount::one_or_more().resolved_max(3), 3);
        assert_eq!(ModeCount::up_to(2).min, 0);
        assert_eq!(ModeCount::exactly(2).resolved_max(5), 2);
    }
}
