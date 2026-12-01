use crate::rules;

pub struct Forbidden {
    pub(crate) condition: rules::Condition,
}

impl Forbidden {
    #[must_use]
    #[rustfmt::skip]
    pub fn citing(self, id: rules::RestrictionId) -> rules::Restriction { id.restriction(!self.condition) }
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
