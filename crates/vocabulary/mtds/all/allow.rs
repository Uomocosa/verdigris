use crate::logic;
use crate::terms;

pub fn allow(
    all: &terms::All,
    restriction: logic::RestrictionId,
    alternative: logic::Condition,
    holder: impl Into<terms::ArgRef>,
) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(restriction),
            change: terms::Change::Allow {
                holder: holder.into(),
                when: alternative,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::creature;

    use super::allow;

    #[test]
    fn test_usage() {
        let ability = allow(
            &card_text::all(creature()),
            logic::RestrictionId::rule("test/untapped"),
            card_text::has_keyword(terms::KeywordId("702.9/flying"))
                .of(terms::ArgId("test/attacker")),
            terms::ArgId("test/attacker"),
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(logic::RestrictionId::rule("test/untapped",)),
                change: terms::Change::Allow {
                    holder: terms::ArgId("test/attacker").into(),
                    when: card_text::has_keyword(terms::KeywordId("702.9/flying"))
                        .of(terms::ArgId("test/attacker")),
                },
            })
        );
    }
}
