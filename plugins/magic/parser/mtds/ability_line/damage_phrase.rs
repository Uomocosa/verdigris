use magic_vocabulary::THIS;
use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn damage_phrase(input: &mut &str) -> ModalResult<logic::Effect> {
    let amount = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" damage to ").parse_next(input)?;
    let filter = grammar::spell_line::SpellLine::spell_filter.parse_next(input)?;
    literal(".").parse_next(input)?;
    Ok(THIS.deal(card_text::damage(amount)).to(card_text::target(1, filter)))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::THIS;
    use magic_vocabulary::card_text;

    use super::damage_phrase;

    #[test]
    fn test_usage() {
        let mut input = "2 damage to any target.";
        let parsed = damage_phrase(&mut input).expect("damage phrase parses");
        assert_eq!(
            parsed,
            THIS.deal(card_text::damage(2)).to(card_text::target(1, card_text::any_target()))
        );
    }
}
