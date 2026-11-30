use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;

use crate::grammar;

pub fn this_effect(input: &mut &str) -> ModalResult<effects::Effect> {
    alt((
        grammar::ability_line::AbilityLine::it_gets,
        grammar::ability_line::AbilityLine::draw_phrase,
        grammar::ability_line::AbilityLine::gain_life_phrase,
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::THIS;
    use vocabulary::cards;
    use vocabulary::effects;

    use super::this_effect;

    #[test]
    fn test_usage() {
        let mut input = "it gets +2/+0 until end of turn.";
        let parsed = this_effect(&mut input).expect("it gets parses");
        assert_eq!(
            parsed,
            THIS.get(cards::PowerToughness {
                power: 2,
                toughness: 0
            })
        );
        let mut input = "draw a card.";
        let parsed = this_effect(&mut input).expect("draw parses");
        assert_eq!(parsed, effects::draw(1));
    }
}
