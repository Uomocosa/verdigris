use vocabulary::counters;
use vocabulary::effects;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

use crate::grammar;

pub fn gets_counters_phrase(input: &mut &str) -> ModalResult<effects::Effect> {
    literal("gets ").parse_next(input)?;
    let count = grammar::spell_line::SpellLine::number.parse_next(input)?;
    literal(" poison counters").parse_next(input)?;
    Ok(effects::get(counters::CounterAmount {
        count,
        kind: counters::POISON,
    }))
}

#[cfg(test)]
mod tests {
    use vocabulary::counters;
    use vocabulary::effects;

    use super::gets_counters_phrase;

    #[test]
    fn test_usage() {
        let mut input = "gets three poison counters";
        let parsed = gets_counters_phrase(&mut input).expect("caress tail parses");
        assert_eq!(
            parsed,
            effects::get(counters::CounterAmount {
                count: 3,
                kind: counters::POISON,
            })
        );
    }
}
