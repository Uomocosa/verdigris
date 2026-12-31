use verdigris_rule_engine::actions;

use crate::OpenQuestion;

pub fn from_choice(choice: &actions::Choice, card: Option<u64>) -> OpenQuestion {
    match choice {
        actions::Choice::Pick(pick) => OpenQuestion {
            text: if *pick.id == *verdigris_rule_engine::ORDER_TRIGGERS {
                "The demo can't show this choice yet: order of triggers".to_owned()
            } else if *pick.id == *verdigris_rule_engine::CHOOSE_TARGETS {
                "Choose a target".to_owned()
            } else if *pick.id == *verdigris_rule_engine::GRAVEYARD_ORDER {
                "Choose the order your cards go to your graveyard".to_owned()
            } else if (*pick.id).contains("discard") {
                format!(
                    "Discard {} {}",
                    OpenQuestion::count_words(pick.count),
                    if pick.count.max == 1 { "card" } else { "cards" }
                )
            } else if *pick.id == *verdigris_rule_engine::MAY {
                "You may choose".to_string()
            } else {
                format!(
                    "Choose {} to {}",
                    OpenQuestion::count_words(pick.count),
                    (*pick.id).rsplit('/').next().unwrap_or(*pick.id).replace('-', " ")
                )
            },
            minimum: pick.count.min,
            maximum: pick.count.max,
            card: card.or_else(|| pick.source.map(bevy::prelude::Entity::to_bits)),
        },
        actions::Choice::CombatDamage(damage) => {
            let needed = u32::try_from(damage.needed.len()).unwrap_or(u32::MAX);
            OpenQuestion {
                text: "Divide combat damage".to_owned(),
                minimum: needed,
                maximum: needed,
                card: damage.needed.first().map(|assignment| assignment.source.to_bits()).or(card),
            }
        }
        actions::Choice::Replacement(replacement) => {
            let options = u32::try_from(replacement.options.len()).unwrap_or(u32::MAX);
            OpenQuestion {
                text: "The demo can't show this choice yet: replacement effects".to_owned(),
                minimum: 1,
                maximum: options,
                card,
            }
        }
        actions::Choice::Modes(modes) => OpenQuestion {
            text: format!(
                "Choose {} {}",
                OpenQuestion::count_words(modes.count),
                if modes.count.min == modes.count.max && modes.count.max == 1 {
                    "mode"
                } else {
                    "modes"
                }
            ),
            minimum: modes.count.min,
            maximum: modes.count.max,
            card: card.or_else(|| Some(modes.source.to_bits())),
        },
        actions::Choice::Number(number) => OpenQuestion {
            text: "Choose a number".to_owned(),
            minimum: 0,
            maximum: number.maximum,
            card: card.or_else(|| Some(number.source.to_bits())),
        },
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions;

    use super::from_choice;

    #[test]
    fn test_usage() {
        let choice = actions::Choice::Number(actions::NumberChoice {
            player: verdigris_rule_engine::players::PlayerId(Entity::PLACEHOLDER),
            source: Entity::PLACEHOLDER,
            maximum: 3,
        });
        let question = from_choice(&choice, None);
        assert_eq!(question.text, "Choose a number");
        assert_eq!(question.maximum, 3);
    }
}
