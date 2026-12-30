use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn draw_rest(input: &mut &str) -> ModalResult<logic::Effect> {
    literal(" ").parse_next(input)?;
    let count = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" cards.").parse_next(input)?;
    Ok(card_text::draw(count))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;

    use super::draw_rest;

    #[test]
    fn test_usage() {
        let mut input = " two cards.";
        let parsed = draw_rest(&mut input).expect("draw rest parses");
        assert_eq!(parsed, card_text::draw(2));
    }
}
