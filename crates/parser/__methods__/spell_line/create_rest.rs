use vocabulary::card_text;
use vocabulary::logic;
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
    Ok(card_text::creates(count, token))
}

#[cfg(test)]
mod tests {
    use vocabulary::card_text;
    use vocabulary::terms;

    use super::create_rest;

    #[test]
    fn test_usage() {
        let mut input = " two 1/1 white Soldier creature tokens.";
        let parsed = create_rest(&mut input).expect("raise the alarm parses");
        let soldier: fn() -> vocabulary::terms::CardDefinition = || {
            vocabulary::card_text::cards::creature(
                "Soldier",
                vocabulary::cost![W],
                vocabulary::pt!(1, 1),
            )
        };
        assert_eq!(
            parsed,
            card_text::creates(2, terms::TokenDefinition::from(soldier))
        );
    }
}
