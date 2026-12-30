use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn it_deals(input: &mut &str) -> ModalResult<logic::Effect> {
    literal("it deals ").parse_next(input)?;
    grammar::ability_line::AbilityLine::damage_phrase.parse_next(input)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::THIS;
    use magic_vocabulary::card_text;

    use super::it_deals;

    #[test]
    fn test_usage() {
        let mut input = "it deals 2 damage to any target.";
        let parsed = it_deals(&mut input).expect("it deals parses");
        assert_eq!(
            parsed,
            THIS.deal(card_text::damage(2)).to(card_text::target(1, card_text::any_target()))
        );
    }
}
