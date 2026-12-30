use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn counter_rest(input: &mut &str) -> ModalResult<logic::Effect> {
    literal(" target ").parse_next(input)?;
    let filter = grammar::spell_line::SpellLine::spell_filter.parse_next(input)?;
    literal(".").parse_next(input)?;
    Ok(card_text::counter(card_text::target(1, filter)))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;

    use super::counter_rest;

    #[test]
    fn test_usage() {
        let mut input = " target instant spell.";
        let parsed = counter_rest(&mut input).expect("counter rest parses");
        assert_eq!(
            parsed,
            card_text::counter(card_text::target(
                1,
                card_text::spell() & magic_vocabulary::INSTANT
            ))
        );
    }
}
