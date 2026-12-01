use crate::effects;
use crate::rules;
use crate::terms;

pub fn as_though(
    all: &terms::All,
    restriction: rules::RestrictionId,
    holder: impl Into<rules::ArgRef>,
) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::Restriction(restriction),
            change: rules::Change::AsThough {
                holder: holder.into(),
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

    use super::as_though;

    #[test]
    fn test_usage() {
        let ability = as_though(
            &card_text::all(creature()),
            rules::RestrictionId::rule("test/untapped"),
            rules::ArgId("test/attacker"),
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::Restriction(rules::RestrictionId::rule("test/untapped",)),
                change: rules::Change::AsThough {
                    holder: rules::ArgId("test/attacker").into(),
                },
            })
        );
    }
}
