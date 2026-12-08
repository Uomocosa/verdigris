use vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

pub fn token_kind(input: &mut &str) -> ModalResult<logic::TokenDefinition> {
    literal("1/1 white Soldier creature tokens.")
        .map(|_| {
            let soldier: fn() -> vocabulary::logic::CardDefinition = || {
                vocabulary::card_text::cards::token([vocabulary::WHITE])
                    .creature(vocabulary::pt!(1, 1))
                    .subtype(vocabulary::SOLDIER)
            };
            logic::TokenDefinition::from(soldier)
        })
        .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::card_text;
    use vocabulary::logic;

    use super::token_kind;

    #[test]
    fn test_usage() {
        let mut input = "1/1 white Soldier creature tokens.";
        let parsed = token_kind(&mut input).expect("soldier tokens parse");
        let soldier: fn() -> vocabulary::logic::CardDefinition = || {
            vocabulary::card_text::cards::token([vocabulary::WHITE])
                .creature(vocabulary::pt!(1, 1))
                .subtype(vocabulary::SOLDIER)
        };
        assert_eq!(
            card_text::CreatesEffect::of(2u32.into(), parsed),
            card_text::CreatesEffect::of(2u32.into(), logic::TokenDefinition::from(soldier))
        );
    }

    #[test]
    fn unknown_tokens_stay_unparsed() {
        let mut input = "2/2 black Zombie creature tokens.";
        assert!(token_kind(&mut input).is_err());
    }
}
