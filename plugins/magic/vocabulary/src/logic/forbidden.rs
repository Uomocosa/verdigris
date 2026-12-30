use derive_more::Deref;

use crate::logic;
use crate::terms;

#[derive(Deref)]
/// A condition that a rule forbids, awaiting a restriction id to cite.
pub struct Forbidden(pub(crate) logic::Condition);

impl Forbidden {
    #[must_use]
    pub fn citing(self, id: logic::RestrictionId) -> terms::Restriction {
        let Self(condition) = self;
        id.restriction(!condition)
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;

    #[test]
    fn test_usage() {
        let id = logic::RestrictionId::rule("120.8/zero-damage");
        let restriction = card_text::forbid(logic::Condition::True).citing(id);
        assert_eq!(restriction.id, id);
        assert_eq!(restriction.condition, !logic::Condition::True);
        assert!(!restriction.unwaivable);
    }
}
