use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::cut_err;
use winnow::token::literal;

use crate::grammar;

pub fn create_rest(input: &mut &str) -> ModalResult<effects::Effect> {
    literal(" ").parse_next(input)?;
    let count = cut_err(grammar::spell_line::SpellLine::word_number).parse_next(input)?;
    cut_err(literal(" ")).parse_next(input)?;
    let token = cut_err(grammar::spell_line::SpellLine::token_kind).parse_next(input)?;
    Ok(effects::creates(count, token))
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;

    use super::create_rest;

    #[test]
    fn test_usage() {
        let mut input = " two 1/1 white Soldier creature tokens.";
        let parsed = create_rest(&mut input).expect("raise the alarm parses");
        let soldier: fn() -> vocabulary::cards::CardDefinition =
            || vocabulary::cards::creature("Soldier", vocabulary::cost![W], vocabulary::pt!(1, 1));
        assert_eq!(
            parsed,
            effects::creates(2, effects::TokenDefinition::from(soldier))
        );
    }
}
