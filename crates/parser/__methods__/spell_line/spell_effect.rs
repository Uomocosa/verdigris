use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;

use crate::grammar;

pub fn spell_effect(input: &mut &str) -> ModalResult<effects::Effect> {
    alt((
        grammar::spell_line::SpellLine::bolt,
        grammar::spell_line::SpellLine::destroy,
        grammar::spell_line::SpellLine::counter,
        grammar::spell_line::SpellLine::draw,
        grammar::spell_line::SpellLine::targeted,
        grammar::spell_line::SpellLine::create,
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;

    use super::spell_effect;

    #[test]
    fn test_usage() {
        let mut input = "Draw two cards.";
        let parsed = spell_effect(&mut input).expect("draw dispatches");
        assert_eq!(parsed, effects::draw(2));
    }
}
