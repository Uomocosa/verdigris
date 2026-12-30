use crate::logic;
use crate::terms;

pub fn with_card(ability: logic::Ability, card: &'static str) -> logic::Ability {
    match ability {
        logic::Ability::Static(terms::StaticAbility::Continuous(mut continuous)) => {
            if let terms::Modification::Rule(terms::RuleChange {
                change: terms::Change::Restrict { restriction, .. },
                ..
            }) = &mut continuous.modification
                && restriction.id.card == logic::RestrictionId::UNSET
            {
                restriction.id.card = card;
            }
            logic::Ability::Static(terms::StaticAbility::Continuous(continuous))
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use crate::card_text;

    use crate::events;

    use super::with_card;

    #[test]
    fn test_usage() {
        let ability = card_text::all(PLAYER).cant::<events::Draw>(events::Draw::PLAYER);
        let stamped = with_card(logic::Ability::from(ability.clone()), "test_card");
        assert_eq!(
            stamped,
            logic::Ability::from(terms::Continuous {
                filter: ability.filter,
                modification: terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::Draw>(),
                    change: terms::Change::Restrict {
                        holder: events::Draw::PLAYER.into(),
                        restriction: logic::RestrictionId {
                            card: "test_card",
                            kind: "cant",
                            event: events::Draw::ID,
                        }
                        .restriction(!logic::Condition::True),
                    },
                }),
                as_long_as: None,
                functions_in: None,
                pair: None,
            })
        );
    }
}
