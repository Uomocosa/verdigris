use magic_vocabulary::POISON;
use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use magic_vocabulary::terms;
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
    use magic_vocabulary::card_text;

    use magic_vocabulary::POISON;
    use magic_vocabulary::terms;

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
