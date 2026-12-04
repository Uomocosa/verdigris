use crate::logic;
use crate::logic::event::Event;
use crate::terms;

pub fn restriction<E: Event>(
    all: &terms::All,
    holder: impl Into<terms::ArgRef>,
    requirement: logic::Condition,
) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<E>(),
            change: terms::Change::Restrict {
                holder: holder.into(),
                restriction: logic::RestrictionId {
                    card: logic::RestrictionId::UNSET,
                    kind: "restriction",
                    event: E::ID,
                }
                .restriction(requirement),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    use super::restriction;

    #[test]
    fn test_usage() {
        let ability = restriction::<events::Attack>(
            &card_text::all(creature()),
            events::Attack::ATTACKER,
            logic::Condition::True,
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::Restrict {
                    holder: events::Attack::ATTACKER.into(),
                    restriction: logic::RestrictionId {
                        card: logic::RestrictionId::UNSET,
                        kind: "restriction",
                        event: events::Attack::ID,
                    }
                    .restriction(logic::Condition::True),
                },
            })
        );
    }
}
