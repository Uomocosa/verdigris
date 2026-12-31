use verdigris_rule_engine::prelude::Condition;

use crate::MagicMatch;

pub fn mode_filter_words(condition: &Condition) -> Option<String> {
    match condition {
        Condition::CardType(card_type) => Some(format!("{card_type:?}").to_lowercase()),
        Condition::IsOneOfThesePlayers(_) | Condition::AnyPlayer(_, _) => Some("player".to_owned()),
        Condition::All(children) => {
            let words: Vec<String> =
                children.iter().filter_map(MagicMatch::mode_filter_words).collect();
            (!words.is_empty()).then(|| words.join(" "))
        }
        Condition::Any(children) => {
            let words: Vec<String> =
                children.iter().map(MagicMatch::mode_filter_words).collect::<Option<_>>()?;
            (!words.is_empty()).then(|| words.join(" or "))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::CardType;
    use verdigris_rule_engine::prelude::Condition;

    use super::mode_filter_words;

    #[test]
    fn test_usage() {
        assert_eq!(
            mode_filter_words(&Condition::CardType(CardType::Creature)).as_deref(),
            Some("creature")
        );
        assert_eq!(mode_filter_words(&Condition::True), None);
    }
}
