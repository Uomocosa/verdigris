use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn destroy_rest(input: &mut &str) -> ModalResult<effects::Effect> {
    literal(" target ").parse_next(input)?;
    let filter = grammar::spell_line::SpellLine::spell_filter.parse_next(input)?;
    literal(".").parse_next(input)?;
    Ok(effects::destroy(effects::target(1, filter)))
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;

    use super::destroy_rest;

    #[test]
    fn test_usage() {
        let mut input = " target nonblack creature.";
        let parsed = destroy_rest(&mut input).expect("destroy rest parses");
        assert_eq!(
            parsed,
            effects::destroy(effects::target(1, effects::nonblack_creature()))
        );
    }
}
