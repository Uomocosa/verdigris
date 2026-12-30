use winnow::ModalResult;
use winnow::Parser;
use winnow::ascii::digit1;
use winnow::combinator::alt;

use crate::grammar;

pub fn number(input: &mut &str) -> ModalResult<u32> {
    alt((
        grammar::spell_line::SpellLine::word_number,
        digit1.try_map(|digits: &str| digits.parse::<u32>()),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::number;

    #[test]
    fn test_usage() {
        let mut input = "five";
        let parsed = number(&mut input).expect("five parses");
        assert_eq!(parsed, 5);
    }
}
