use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::cut_err;
use winnow::token::literal;

use crate::grammar;

pub fn gain_life_phrase(input: &mut &str) -> ModalResult<logic::Effect> {
    literal("you gain ").parse_next(input)?;
    let life = cut_err(grammar::spell_line::SpellLine::number).parse_next(input)?;
    cut_err(literal(" life.")).parse_next(input)?;
    Ok(magic_vocabulary::YOU.gain_life(life))
}

#[cfg(test)]
mod tests {
    use super::gain_life_phrase;

    #[test]
    fn test_usage() {
        let mut input = "you gain 1 life.";
        let parsed = gain_life_phrase(&mut input).expect("gain life parses");
        assert_eq!(parsed, magic_vocabulary::YOU.gain_life(1));
    }
}
