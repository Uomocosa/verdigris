use crate::logic;
use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct Value(pub i32);

impl Value {
    #[must_use]
    pub const fn or_more(self) -> logic::Comparison {
        let Self(inner) = self;
        logic::Comparison::OrMore(inner)
    }

    #[must_use]
    pub const fn or_less(self) -> logic::Comparison {
        let Self(inner) = self;
        logic::Comparison::OrLess(inner)
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use super::Value;

    #[test]
    fn test_usage() {
        assert_eq!(Value(2).or_more(), logic::Comparison::OrMore(2));
        assert_eq!(Value(2).or_less(), logic::Comparison::OrLess(2));
        assert!(Value(2).or_more().holds(3));
        assert!(!Value(2).or_more().holds(1));
    }
}
