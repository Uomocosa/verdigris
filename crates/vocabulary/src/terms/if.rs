use crate::logic;
use crate::terms;
use derive_more::Deref;

/// The objects or condition an ability is gated on.
///
/// The objects a replacement effect watches, or the condition a text-changing effect holds
/// while (`if_(..).change_text(..)`, 612; a `logic::Condition` reads as the filter asking
/// it, `logic::Filter`).
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct If(pub terms::All);

#[rustfmt::skip]
impl If {
    #[must_use]
    pub fn would<E: logic::event::Event + logic::RoleSet>(self, definition: logic::Definition<E>) -> logic::Would<E> {
        logic::Would::of(&*self, definition)
    }

    /// 612: “change its text” while this condition holds, as a text-changing ability.
    #[must_use]
    pub fn change_text(self, change: terms::TextChangeKind) -> terms::Modification {
        logic::Condition::from((**self).clone()).change_text(change)
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::If;

    #[test]
    fn test_usage() {
        let if_paid = If(terms::All(logic::Filter::from_condition(
            logic::Condition::True,
        )));
        assert_eq!(
            if_paid.change_text(terms::TextChangeKind::RemoveAllInSquareBrackets),
            logic::Condition::True.change_text(terms::TextChangeKind::RemoveAllInSquareBrackets)
        );
    }
}
