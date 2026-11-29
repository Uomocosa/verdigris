use vocabulary::abilities;
use vocabulary::statics;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

use crate::grammar;

pub fn static_rest(input: &mut &str) -> ModalResult<abilities::Ability> {
    alt((
        (
            literal("may play "),
            grammar::spell_line::SpellLine::number,
            literal(" additional lands on each of your turns."),
        )
            .map(|(_, count, _)| {
                abilities::Ability::from(statics::you().play_additional_lands(count))
            }),
        literal("may play lands from your graveyard.").map(|_| {
            abilities::Ability::from(statics::you().play_lands_from(vocabulary::GRAVEYARD))
        }),
        literal("have no maximum hand size.")
            .map(|_| abilities::Ability::from(statics::you().no_maximum_hand_size())),
        literal("may cast spells as though they had flash.").map(|_| {
            abilities::Ability::from(statics::you().cast_spells_as_though_they_had_flash())
        }),
        literal("don't lose unspent mana as steps and phases end.").map(|_| {
            abilities::Ability::from(statics::all(vocabulary::PLAYER).dont_lose_unspent_mana())
        }),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::abilities;
    use vocabulary::statics;

    use super::static_rest;

    #[test]
    fn test_usage() {
        let mut input = "may play two additional lands on each of your turns.";
        let parsed = static_rest(&mut input).expect("azusa tail parses");
        assert_eq!(
            parsed,
            abilities::Ability::from(statics::you().play_additional_lands(2))
        );
    }
}
