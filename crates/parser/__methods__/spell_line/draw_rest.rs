use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn draw_rest(input: &mut &str) -> ModalResult<effects::Effect> {
    literal(" ").parse_next(input)?;
    let count = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" cards.").parse_next(input)?;
    Ok(effects::draw(count))
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;

    use super::draw_rest;

    #[test]
    fn test_usage() {
        let mut input = " two cards.";
        let parsed = draw_rest(&mut input).expect("draw rest parses");
        assert_eq!(parsed, effects::draw(2));
    }
}
