use vocabulary::POISON;
use vocabulary::card_text;
use vocabulary::logic;
use vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn gets_counters_phrase(input: &mut &str) -> ModalResult<logic::Effect> {
    literal("gets ").parse_next(input)?;
    let count = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" poison counters").parse_next(input)?;
    Ok(card_text::get(terms::CounterAmount {
        count: count.into(),
        kind: POISON,
    }))
}

#[cfg(test)]
mod tests {
    use vocabulary::card_text;

    use vocabulary::POISON;
    use vocabulary::terms;

    use super::gets_counters_phrase;

    #[test]
    fn test_usage() {
        let mut input = "gets three poison counters";
        let parsed = gets_counters_phrase(&mut input).expect("caress tail parses");
        assert_eq!(
            parsed,
            card_text::get(terms::CounterAmount {
                count: 3.into(),
                kind: POISON,
            })
        );
    }
}
