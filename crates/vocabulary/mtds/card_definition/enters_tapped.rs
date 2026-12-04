use crate::logic;
use crate::terms;

pub fn enters_tapped(definition: &logic::CardDefinition) -> bool {
    definition.text.iter().any(|ability| {
        matches!(
            ability,
            logic::Ability::Static(terms::StaticAbility::Replacement(
                terms::Replacement::EntersTapped
            ))
        )
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;

    use super::enters_tapped;

    #[test]
    fn test_usage() {
        let definition = cards::land("Gruul Guildgate", []).with_enters_tapped();
        assert!(enters_tapped(&definition));
    }
}
