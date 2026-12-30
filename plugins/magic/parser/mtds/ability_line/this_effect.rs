use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;

use crate::grammar;

pub fn this_effect(input: &mut &str) -> ModalResult<logic::Effect> {
    alt((
        grammar::ability_line::AbilityLine::it_gets,
        grammar::ability_line::AbilityLine::it_deals,
        grammar::ability_line::AbilityLine::you_may_have_it_deal,
        grammar::ability_line::AbilityLine::draw_phrase,
        grammar::ability_line::AbilityLine::gain_life_phrase,
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::terms;

    use magic_vocabulary::card_text;

    use magic_vocabulary::THIS;

    use super::this_effect;

    #[test]
    fn test_usage() {
        let mut input = "it gets +2/+0 until end of turn.";
        let parsed = this_effect(&mut input).expect("it gets parses");
        assert_eq!(
            parsed,
            THIS.get(terms::PowerToughness {
                power: 2,
                toughness: 0
            })
            .until_end_of_turn()
        );
        let mut input = "draw a card.";
        let parsed = this_effect(&mut input).expect("draw parses");
        assert_eq!(parsed, card_text::draw(1));
    }
}
