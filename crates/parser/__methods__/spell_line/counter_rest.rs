use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn counter_rest(input: &mut &str) -> ModalResult<effects::Effect> {
    literal(" target ").parse_next(input)?;
    let filter = grammar::spell_line::SpellLine::spell_filter.parse_next(input)?;
    literal(".").parse_next(input)?;
    Ok(effects::counter(effects::target(1, filter)))
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;

    use super::counter_rest;

    #[test]
    fn test_usage() {
        let mut input = " target instant spell.";
        let parsed = counter_rest(&mut input).expect("counter rest parses");
        assert_eq!(
            parsed,
            effects::counter(effects::target(1, effects::instant_spell()))
        );
    }
}
