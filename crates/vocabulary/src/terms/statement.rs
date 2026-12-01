use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Statement<Id> {
    pub id: Id,
    pub condition: logic::Condition,
    pub unwaivable: bool,
}

#[atomic_delegates]
impl Statement<terms::DefinitionId> {
    #[must_use]
    pub fn lethal_damage() -> Self {}
}

#[atomic_delegates]
impl<Id> Statement<Id> {
    #[must_use]
    pub fn unwaivable(self) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;

    use crate::terms;

    use super::Statement;

    #[test]
    fn test_usage() {
        let restriction = logic::RestrictionId::rule("509.1a/untapped")
            .restriction(!card_text::has::<terms::Tapped>());
        assert_eq!(
            restriction.id,
            logic::RestrictionId::rule("509.1a/untapped")
        );
        assert!(!restriction.unwaivable);
        let made_unwaivable: Statement<logic::RestrictionId> = restriction.unwaivable();
        assert!(made_unwaivable.unwaivable);
        assert_eq!(
            made_unwaivable.id,
            logic::RestrictionId::rule("509.1a/untapped")
        );
    }
}
