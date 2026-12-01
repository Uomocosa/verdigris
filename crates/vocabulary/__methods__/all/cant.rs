use crate::effects;
use crate::rules;
use crate::rules::traits::event::Event;
use crate::terms;

pub fn cant<E: Event>(all: &terms::All, holder: impl Into<rules::ArgRef>) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<E>(),
            change: rules::Change::Restrict {
                holder: holder.into(),
                restriction: rules::RestrictionId {
                    card: rules::RestrictionId::UNSET,
                    kind: "cant",
                    event: E::ID,
                }
                .restriction(!rules::Condition::True),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::PLAYER;
    use crate::rules::traits::event::Event;

    use super::cant;

    #[test]
    fn test_usage() {
        let ability = cant::<events::Draw>(&card_text::all(PLAYER), events::Draw::PLAYER);
        assert_eq!(
            ability.filter,
            effects::Filter::player() & effects::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Draw>(),
                change: rules::Change::Restrict {
                    holder: events::Draw::PLAYER.into(),
                    restriction: rules::RestrictionId {
                        card: rules::RestrictionId::UNSET,
                        kind: "cant",
                        event: events::Draw::ID,
                    }
                    .restriction(!rules::Condition::True),
                },
            })
        );
    }
}
