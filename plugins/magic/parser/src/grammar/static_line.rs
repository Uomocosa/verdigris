use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{alt, cut_err, eof, terminated};
use winnow::token::literal;

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct StaticLine(pub String);

impl StaticLine {
    pub(crate) fn from_card_line(name: &str, line: &str) -> Self {
        Self(line.replace(name, "~"))
    }
}

#[rustfmt::skip]
impl StaticLine {
    pub(crate) fn ability(&self) -> Result<logic::Ability, usize> { terminated(Self::line, eof).parse(self.as_str()).map_err(|error| error.offset()) }
}

impl StaticLine {
    pub(crate) fn opening_hand(input: &mut &str) -> ModalResult<logic::Ability> {
        literal("If ").parse_next(input)?;
        cut_err(Self::opening_hand_rest).parse_next(input)
    }

    pub(crate) fn mana(input: &mut &str) -> ModalResult<logic::Ability> {
        literal("{T}: ").parse_next(input)?;
        cut_err(Self::mana_rest).parse_next(input)
    }

    pub(crate) fn static_phrase(input: &mut &str) -> ModalResult<logic::Ability> {
        alt((literal("You "), literal("Players "))).parse_next(input)?;
        cut_err(Self::static_rest).parse_next(input)
    }
}

#[atomic_delegates]
impl StaticLine {
    pub(crate) fn line(input: &mut &str) -> ModalResult<logic::Ability> {}

    pub(crate) fn opening_hand_rest(input: &mut &str) -> ModalResult<logic::Ability> {}

    pub(crate) fn mana_rest(input: &mut &str) -> ModalResult<logic::Ability> {}

    pub(crate) fn static_rest(input: &mut &str) -> ModalResult<logic::Ability> {}
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic;

    use magic_vocabulary::card_text;

    use crate::grammar;

    #[test]
    fn test_usage() {
        let line = grammar::static_line::StaticLine::from_card_line(
            "Azusa, Lost but Seeking",
            "You may play two additional lands on each of your turns.",
        );
        assert_eq!(
            line.as_str(),
            "You may play two additional lands on each of your turns."
        );
        assert_eq!(
            line.ability().expect("azusa parses"),
            logic::Ability::from(card_text::you().play_additional_lands(2))
        );
    }

    #[test]
    fn static_phrases_match_their_reference_builders() {
        let parsed = |text: &str| {
            grammar::static_line::StaticLine::from_card_line("Card", text)
                .ability()
                .expect("the static line parses")
        };
        assert_eq!(
            parsed("You may play lands from your graveyard."),
            logic::Ability::from(
                card_text::you()
                    .play_lands_from(magic_vocabulary::GRAVEYARD.of(magic_vocabulary::YOU)),
            )
        );
        assert_eq!(
            parsed("Players don't lose unspent mana as steps and phases end."),
            logic::Ability::from(card_text::all(magic_vocabulary::PLAYER).dont_lose_unspent_mana())
        );
        assert_eq!(
            parsed("You have no maximum hand size."),
            logic::Ability::from(card_text::you().no_maximum_hand_size())
        );
        assert_eq!(
            parsed("You may cast spells as though they had flash."),
            logic::Ability::from(card_text::you().cast_spells_as_though_they_had_flash())
        );
        assert_eq!(
            parsed("{T}: Add {C}."),
            logic::Ability::from(card_text::tap_add(logic::ManaType::Colorless))
        );
        assert_eq!(
            parsed(
                "If this card is in your opening hand, you may begin the game with it on the battlefield."
            ),
            logic::Ability::from(card_text::begin_the_game_with_it_on_the_battlefield())
        );
    }

    #[test]
    fn unknown_static_lines_report_the_stopping_offset() {
        let line = grammar::static_line::StaticLine::from_card_line("Card", "Flying.");
        assert!(line.ability().is_err());
    }
}
