use crate::logic;
use crate::terms;

pub const fn restriction(
    restriction_id: logic::RestrictionId,
    condition: logic::Condition,
) -> terms::Restriction {
    terms::Restriction {
        id: restriction_id,
        condition,
        unwaivable: false,
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;

    use crate::terms;

    use super::restriction;

    #[test]
    fn test_usage() {
        let id = logic::RestrictionId::rule("509.1a/untapped");
        let built = restriction(id, !card_text::has::<terms::Tapped>());
        assert_eq!(built.id, logic::RestrictionId::rule("509.1a/untapped"));
        assert_eq!(built.condition, !card_text::has::<terms::Tapped>());
    }
}
