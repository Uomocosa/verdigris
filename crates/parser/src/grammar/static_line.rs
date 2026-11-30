use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use vocabulary::abilities;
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
    pub(crate) fn ability(&self) -> Result<abilities::Ability, usize> { terminated(Self::line, eof).parse(self.as_str()).map_err(|error| error.offset()) }
}

impl StaticLine {
    pub(crate) fn opening_hand(input: &mut &str) -> ModalResult<abilities::Ability> {
        literal("If ").parse_next(input)?;
        cut_err(Self::opening_hand_rest).parse_next(input)
    }

    pub(crate) fn mana(input: &mut &str) -> ModalResult<abilities::Ability> {
        literal("{T}: ").parse_next(input)?;
        cut_err(Self::mana_rest).parse_next(input)
    }

    pub(crate) fn static_phrase(input: &mut &str) -> ModalResult<abilities::Ability> {
        alt((literal("You "), literal("Players "))).parse_next(input)?;
        cut_err(Self::static_rest).parse_next(input)
    }
}

#[atomic_delegates]
impl StaticLine {
    pub(crate) fn line(input: &mut &str) -> ModalResult<abilities::Ability> {}

    pub(crate) fn opening_hand_rest(input: &mut &str) -> ModalResult<abilities::Ability> {}

    pub(crate) fn mana_rest(input: &mut &str) -> ModalResult<abilities::Ability> {}

    pub(crate) fn static_rest(input: &mut &str) -> ModalResult<abilities::Ability> {}
}

#[cfg(test)]
mod tests {
    use vocabulary::abilities;
    use vocabulary::cards;
    use vocabulary::statics;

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
            abilities::Ability::from(statics::you().play_additional_lands(2))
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
            abilities::Ability::from(statics::you().play_lands_from(vocabulary::GRAVEYARD))
        );
        assert_eq!(
            parsed("Players don't lose unspent mana as steps and phases end."),
            abilities::Ability::from(statics::all(vocabulary::PLAYER).dont_lose_unspent_mana())
        );
        assert_eq!(
            parsed("You have no maximum hand size."),
            abilities::Ability::from(statics::you().no_maximum_hand_size())
        );
        assert_eq!(
            parsed("You may cast spells as though they had flash."),
            abilities::Ability::from(statics::you().cast_spells_as_though_they_had_flash())
        );
        assert_eq!(
            parsed("{T}: Add {C}."),
            abilities::Ability::from(abilities::tap_add(cards::ManaType::Colorless))
        );
        assert_eq!(
            parsed(
                "If this card is in your opening hand, you may begin the game with it on the battlefield."
            ),
            abilities::Ability::from(abilities::begin_the_game_with_it_on_the_battlefield())
        );
    }

    #[test]
    fn unknown_static_lines_report_the_stopping_offset() {
        let line = grammar::static_line::StaticLine::from_card_line("Card", "Flying.");
        assert!(line.ability().is_err());
    }
}
