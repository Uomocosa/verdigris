use crate::effects;
use crate::rules;
use crate::terms;

pub fn with_card(ability: terms::Ability, card: &'static str) -> terms::Ability {
    match ability {
        terms::Ability::Static(terms::StaticAbility::Continuous(mut continuous)) => {
            if let effects::Modification::Rule(rules::RuleChange {
                change: rules::Change::Restrict { restriction, .. },
                ..
            }) = &mut continuous.modification
                && restriction.id.card == rules::RestrictionId::UNSET
            {
                restriction.id.card = card;
            }
            terms::Ability::Static(terms::StaticAbility::Continuous(continuous))
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::PLAYER;
    use crate::rules::traits::event::Event;

    use super::with_card;

    #[test]
    fn test_usage() {
        let ability = card_text::all(PLAYER).cant::<events::Draw>(events::Draw::PLAYER);
        let stamped = with_card(terms::Ability::from(ability.clone()), "test_card");
        assert_eq!(
            stamped,
            terms::Ability::from(terms::Continuous {
                filter: ability.filter,
                modification: effects::Modification::Rule(rules::RuleChange {
                    target: rules::Target::event::<events::Draw>(),
                    change: rules::Change::Restrict {
                        holder: events::Draw::PLAYER.into(),
                        restriction: rules::RestrictionId {
                            card: "test_card",
                            kind: "cant",
                            event: events::Draw::ID,
                        }
                        .restriction(!rules::Condition::True),
                    },
                }),
                as_long_as: None,
            })
        );
    }
}
