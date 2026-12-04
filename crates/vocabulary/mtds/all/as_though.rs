use crate::logic;
use crate::terms;

pub fn as_though(
    all: &terms::All,
    restriction: logic::RestrictionId,
    holder: impl Into<terms::ArgRef>,
) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(restriction),
            change: terms::Change::AsThough {
                holder: holder.into(),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::creature;

    use super::as_though;

    #[test]
    fn test_usage() {
        let ability = as_though(
            &card_text::all(creature()),
            logic::RestrictionId::rule("test/untapped"),
            terms::ArgId("test/attacker"),
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(logic::RestrictionId::rule("test/untapped",)),
                change: terms::Change::AsThough {
                    holder: terms::ArgId("test/attacker").into(),
                },
            })
        );
    }
}
