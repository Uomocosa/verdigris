use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;

use crate::grammar;

pub fn trigger_effect(input: &mut &str) -> ModalResult<logic::Effect> {
    alt((
        grammar::ability_line::AbilityLine::draw_phrase,
        grammar::ability_line::AbilityLine::gain_life_phrase,
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;

    use super::trigger_effect;

    #[test]
    fn test_usage() {
        let mut input = "you gain 1 life.";
        let parsed = trigger_effect(&mut input).expect("gain life parses");
        assert_eq!(parsed, magic_vocabulary::YOU.gain_life(1));
        let mut input = "draw a card.";
        let parsed = trigger_effect(&mut input).expect("draw parses");
        assert_eq!(parsed, card_text::draw(1));
    }

    #[test]
    fn it_is_not_a_trigger_effect_subject() {
        let mut input = "it gets +2/+2 until end of turn.";
        assert!(trigger_effect(&mut input).is_err());
    }
}
