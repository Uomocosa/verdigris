use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

use crate::grammar;

pub fn static_rest(input: &mut &str) -> ModalResult<logic::Ability> {
    alt((
        (
            literal("may play "),
            grammar::spell_line::SpellLine::number,
            literal(" additional lands on each of your turns."),
        )
            .map(|(_, count, _)| {
                logic::Ability::from(card_text::you().play_additional_lands(count))
            }),
        literal("may play lands from your graveyard.").map(|_| {
            logic::Ability::from(
                card_text::you()
                    .play_lands_from(magic_vocabulary::GRAVEYARD.of(magic_vocabulary::YOU)),
            )
        }),
        literal("have no maximum hand size.")
            .map(|_| logic::Ability::from(card_text::you().no_maximum_hand_size())),
        literal("may cast spells as though they had flash.")
            .map(|_| logic::Ability::from(card_text::you().cast_spells_as_though_they_had_flash())),
        literal("don't lose unspent mana as steps and phases end.").map(|_| {
            logic::Ability::from(card_text::all(magic_vocabulary::PLAYER).dont_lose_unspent_mana())
        }),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;
    use magic_vocabulary::logic;

    use super::static_rest;

    #[test]
    fn test_usage() {
        let mut input = "may play two additional lands on each of your turns.";
        let parsed = static_rest(&mut input).expect("azusa tail parses");
        assert_eq!(
            parsed,
            logic::Ability::from(card_text::you().play_additional_lands(2))
        );
    }
}
