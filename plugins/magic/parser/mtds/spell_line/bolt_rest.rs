use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use magic_vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn bolt_rest(input: &mut &str) -> ModalResult<logic::Effect> {
    literal(" deals ").parse_next(input)?;
    let amount = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" damage to ").parse_next(input)?;
    let filter = grammar::spell_line::SpellLine::spell_filter.parse_next(input)?;
    literal(".").parse_next(input)?;
    Ok(terms::This.deal(card_text::damage(amount)).to(card_text::target(1, filter)))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;
    use magic_vocabulary::terms;

    use super::bolt_rest;

    #[test]
    fn test_usage() {
        let mut input = " deals 3 damage to any target.";
        let parsed = bolt_rest(&mut input).expect("bolt rest parses");
        assert_eq!(
            parsed,
            terms::This
                .deal(card_text::damage(3))
                .to(card_text::target(1, card_text::any_target()))
        );
    }
}
