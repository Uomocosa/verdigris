use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

pub fn token_kind(input: &mut &str) -> ModalResult<logic::TokenDefinition> {
    literal("1/1 white Soldier creature tokens.")
        .map(|_| {
            let soldier: fn() -> magic_vocabulary::logic::CardDefinition = || {
                magic_vocabulary::card_text::cards::token([magic_vocabulary::WHITE])
                    .creature(magic_vocabulary::pt!(1, 1))
                    .subtype(magic_vocabulary::SOLDIER)
            };
            logic::TokenDefinition::from(soldier)
        })
        .parse_next(input)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;
    use magic_vocabulary::logic;

    use super::token_kind;

    #[test]
    fn test_usage() {
        let mut input = "1/1 white Soldier creature tokens.";
        let parsed = token_kind(&mut input).expect("soldier tokens parse");
        let soldier: fn() -> magic_vocabulary::logic::CardDefinition = || {
            magic_vocabulary::card_text::cards::token([magic_vocabulary::WHITE])
                .creature(magic_vocabulary::pt!(1, 1))
                .subtype(magic_vocabulary::SOLDIER)
        };
        assert_eq!(
            card_text::CreateEffect::of(2u32.into(), parsed),
            card_text::CreateEffect::of(2u32.into(), logic::TokenDefinition::from(soldier))
        );
    }

    #[test]
    fn unknown_tokens_stay_unparsed() {
        let mut input = "2/2 black Zombie creature tokens.";
        assert!(token_kind(&mut input).is_err());
    }
}
