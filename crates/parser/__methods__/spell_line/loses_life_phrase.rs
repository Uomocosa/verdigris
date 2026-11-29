use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn loses_life_phrase(input: &mut &str) -> ModalResult<effects::Effect> {
    literal("loses ").parse_next(input)?;
    let life = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" life").parse_next(input)?;
    Ok(effects::lose_life(life))
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;

    use super::loses_life_phrase;

    #[test]
    fn test_usage() {
        let mut input = "loses 3 life";
        let parsed = loses_life_phrase(&mut input).expect("caress tail parses");
        assert_eq!(parsed, effects::lose_life(3));
    }
}
