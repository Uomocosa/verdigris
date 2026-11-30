use vocabulary::THIS;
use vocabulary::cards;
use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::cut_err;
use winnow::token::literal;

use crate::grammar;

pub fn it_gets(input: &mut &str) -> ModalResult<effects::Effect> {
    literal("it gets ").parse_next(input)?;
    let power = cut_err(grammar::spell_line::SpellLine::signed).parse_next(input)?;
    cut_err(literal("/")).parse_next(input)?;
    let toughness = cut_err(grammar::spell_line::SpellLine::signed).parse_next(input)?;
    cut_err(literal(" until end of turn.")).parse_next(input)?;
    Ok(THIS.get(cards::PowerToughness { power, toughness }))
}

#[cfg(test)]
mod tests {
    use vocabulary::THIS;
    use vocabulary::cards;

    use super::it_gets;

    #[test]
    fn test_usage() {
        let mut input = "it gets +2/+2 until end of turn.";
        let parsed = it_gets(&mut input).expect("it gets parses");
        assert_eq!(
            parsed,
            THIS.get(cards::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
    }
}
