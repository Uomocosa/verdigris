use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::cut_err;
use winnow::token::literal;

use crate::grammar;

pub fn create_rest(input: &mut &str) -> ModalResult<logic::Effect> {
    literal(" ").parse_next(input)?;
    let count = cut_err(grammar::spell_line::SpellLine::word_number).parse_next(input)?;
    cut_err(literal(" ")).parse_next(input)?;
    let token = cut_err(grammar::spell_line::SpellLine::token_kind).parse_next(input)?;
    Ok(card_text::CreateEffect::of(count.into(), token).into())
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;
    use magic_vocabulary::logic;

    use super::create_rest;

    #[test]
    fn test_usage() {
        let mut input = " two 1/1 white Soldier creature tokens.";
        let parsed = create_rest(&mut input).expect("raise the alarm parses");
        let soldier: fn() -> magic_vocabulary::logic::CardDefinition = || {
            magic_vocabulary::card_text::cards::token([magic_vocabulary::WHITE])
                .creature(magic_vocabulary::pt!(1, 1))
                .subtype(magic_vocabulary::SOLDIER)
        };
        assert_eq!(
            parsed,
            logic::Effect::from(card_text::CreateEffect::of(
                2u32.into(),
                logic::TokenDefinition::from(soldier)
            ))
        );
    }
}
