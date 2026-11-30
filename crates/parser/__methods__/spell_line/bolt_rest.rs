use vocabulary::effects;
use vocabulary::rules;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn bolt_rest(input: &mut &str) -> ModalResult<effects::Effect> {
    literal(" deals ").parse_next(input)?;
    let amount = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" damage to ").parse_next(input)?;
    let filter = grammar::spell_line::SpellLine::spell_filter.parse_next(input)?;
    literal(".").parse_next(input)?;
    Ok(rules::This.deals(rules::damage(amount)).to(effects::target(1, filter)))
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;
    use vocabulary::rules;

    use super::bolt_rest;

    #[test]
    fn test_usage() {
        let mut input = " deals 3 damage to any target.";
        let parsed = bolt_rest(&mut input).expect("bolt rest parses");
        assert_eq!(
            parsed,
            rules::This.deals(rules::damage(3)).to(effects::target(1, effects::any_target()))
        );
    }
}
