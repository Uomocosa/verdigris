use magic_vocabulary::YOU;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn you_may_have_it_deal(input: &mut &str) -> ModalResult<logic::Effect> {
    literal("you may have it deal ").parse_next(input)?;
    let effect = grammar::ability_line::AbilityLine::damage_phrase.parse_next(input)?;
    Ok(YOU.may(effect))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::THIS;
    use magic_vocabulary::YOU;
    use magic_vocabulary::card_text;

    use super::you_may_have_it_deal;

    #[test]
    fn test_usage() {
        let mut input = "you may have it deal 1 damage to any target.";
        let parsed = you_may_have_it_deal(&mut input).expect("you may have it deal parses");
        assert_eq!(
            parsed,
            YOU.may(
                THIS.deal(card_text::damage(1)).to(card_text::target(1, card_text::any_target()))
            )
        );
    }
}
