use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct Count(pub terms::ArgId);

#[rustfmt::skip]
impl Count {
    #[must_use]
    pub fn is(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::Count(*self, comparison)
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::events;

    use super::Count;

    #[test]
    fn test_usage() {
        let count = Count(events::DeclareAttackers::ATTACKERS);
        assert_eq!(*count, events::DeclareAttackers::ATTACKERS);
        assert_eq!(
            count.is(terms::Value(1).or_less()),
            logic::Condition::Count(
                events::DeclareAttackers::ATTACKERS,
                logic::Comparison::OrLess(1),
            ),
        );
    }
}
