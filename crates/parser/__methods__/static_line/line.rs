use vocabulary::abilities;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;

use crate::grammar;

pub fn line(input: &mut &str) -> ModalResult<abilities::Ability> {
    alt((
        grammar::static_line::StaticLine::opening_hand,
        grammar::static_line::StaticLine::mana,
        grammar::static_line::StaticLine::static_phrase,
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::abilities;
    use vocabulary::statics;

    use super::line;

    #[test]
    fn test_usage() {
        let mut input = "You may play two additional lands on each of your turns.";
        let parsed = line(&mut input).expect("azusa parses");
        assert_eq!(
            parsed,
            abilities::Ability::from(statics::you().play_additional_lands(2))
        );
    }
}
