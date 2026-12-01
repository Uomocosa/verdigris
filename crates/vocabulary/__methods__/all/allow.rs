use crate::effects;
use crate::rules;
use crate::terms;

pub fn allow(
    all: &terms::All,
    restriction: rules::RestrictionId,
    alternative: rules::Condition,
    holder: impl Into<rules::ArgRef>,
) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::Restriction(restriction),
            change: rules::Change::Allow {
                holder: holder.into(),
                when: alternative,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::creature;
    use crate::effects;
    use crate::rules;
    use crate::terms;

    use super::allow;

    #[test]
    fn test_usage() {
        let ability = allow(
            &card_text::all(creature()),
            rules::RestrictionId::rule("test/untapped"),
            rules::has_keyword(terms::KeywordId("702.9/flying")).of(rules::ArgId("test/attacker")),
            rules::ArgId("test/attacker"),
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::Restriction(rules::RestrictionId::rule("test/untapped",)),
                change: rules::Change::Allow {
                    holder: rules::ArgId("test/attacker").into(),
                    when: rules::has_keyword(terms::KeywordId("702.9/flying"))
                        .of(rules::ArgId("test/attacker")),
                },
            })
        );
    }
}
