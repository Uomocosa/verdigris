use crate::logic;
use crate::terms;

pub fn enter_tapped(definition: &logic::CardDefinition) -> bool {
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

    use super::enter_tapped;

    #[test]
    fn test_usage() {
        let definition = cards::land("Gruul Guildgate", []).with_enter_tapped();
        assert!(enter_tapped(&definition));
    }
}
