use vocabulary::card_text;
use vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn loses_life_phrase(input: &mut &str) -> ModalResult<logic::Effect> {
    literal("loses ").parse_next(input)?;
    let life = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" life").parse_next(input)?;
    Ok(card_text::lose_life(life))
}

#[cfg(test)]
mod tests {
    use vocabulary::card_text;

    use super::loses_life_phrase;

    #[test]
    fn test_usage() {
        let mut input = "loses 3 life";
        let parsed = loses_life_phrase(&mut input).expect("caress tail parses");
        assert_eq!(parsed, card_text::lose_life(3));
    }
}
