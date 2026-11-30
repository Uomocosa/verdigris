use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

pub fn token_kind(input: &mut &str) -> ModalResult<effects::TokenDefinition> {
    literal("1/1 white Soldier creature tokens.")
        .map(|_| {
            let soldier: fn() -> vocabulary::cards::CardDefinition = || {
                vocabulary::cards::creature("Soldier", vocabulary::cost![W], vocabulary::pt!(1, 1))
            };
            effects::TokenDefinition::from(soldier)
        })
        .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;

    use super::token_kind;

    #[test]
    fn test_usage() {
        let mut input = "1/1 white Soldier creature tokens.";
        let parsed = token_kind(&mut input).expect("soldier tokens parse");
        let soldier: fn() -> vocabulary::cards::CardDefinition =
            || vocabulary::cards::creature("Soldier", vocabulary::cost![W], vocabulary::pt!(1, 1));
        assert_eq!(
            effects::creates(2, parsed),
            effects::creates(2, effects::TokenDefinition::from(soldier))
        );
    }

    #[test]
    fn unknown_tokens_stay_unparsed() {
        let mut input = "2/2 black Zombie creature tokens.";
        assert!(token_kind(&mut input).is_err());
    }
}
