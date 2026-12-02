use derive_more::Deref;

use crate::rules;

#[derive(Deref)]
pub struct Forbidden(pub(crate) rules::Condition);

impl Forbidden {
    #[must_use]
    pub fn citing(self, id: rules::RestrictionId) -> rules::Restriction {
        let Self(condition) = self;
        id.restriction(!condition)
    }
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let id = rules::RestrictionId::rule("120.8/zero-damage");
        let restriction = rules::forbid(rules::Condition::True).citing(id);
        assert_eq!(restriction.id, id);
        assert_eq!(restriction.condition, !rules::Condition::True);
        assert!(!restriction.unwaivable);
    }
}
