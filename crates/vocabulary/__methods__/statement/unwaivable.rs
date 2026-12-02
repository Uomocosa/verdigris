use crate::terms;

pub fn unwaivable<Id>(statement: terms::Statement<Id>) -> terms::Statement<Id> {
    terms::Statement {
        unwaivable: true,
        ..statement
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;

    use crate::terms;

    use super::unwaivable;

    #[test]
    fn test_usage() {
        let restriction = logic::RestrictionId::rule("509.1a/untapped")
            .restriction(!card_text::has::<terms::Tapped>());
        assert!(!restriction.unwaivable);
        let made_unwaivable = unwaivable(restriction);
        assert!(made_unwaivable.unwaivable);
        assert_eq!(
            made_unwaivable.id,
            logic::RestrictionId::rule("509.1a/untapped")
        );
    }
}
