use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use magic_vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{eof, terminated};

#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct AbilityLine(pub String);

impl AbilityLine {
    pub(crate) fn from_card_line(name: &str, line: &str) -> Self {
        Self(line.replace(name, "~").replace("this creature", "~"))
    }
}

#[rustfmt::skip]
impl AbilityLine {
    pub(crate) fn abilities(&self) -> Result<Vec<terms::TriggeredAbility>, usize> { terminated(Self::ability_line, eof).parse(self.as_str()).map_err(|error| error.offset()) }
}

#[atomic_delegates]
impl AbilityLine {
    pub(crate) fn ability_line(input: &mut &str) -> ModalResult<Vec<terms::TriggeredAbility>> {}

    pub(crate) fn trigger_event(input: &mut &str) -> ModalResult<Vec<terms::TriggerEvent>> {}

    pub(crate) fn this_effect(input: &mut &str) -> ModalResult<magic_vocabulary::logic::Effect> {}

    pub(crate) fn trigger_effect(input: &mut &str) -> ModalResult<magic_vocabulary::logic::Effect> {
    }

    pub(crate) fn draw_phrase(input: &mut &str) -> ModalResult<magic_vocabulary::logic::Effect> {}

    pub(crate) fn gain_life_phrase(
        input: &mut &str,
    ) -> ModalResult<magic_vocabulary::logic::Effect> {
    }

    pub(crate) fn it_gets(input: &mut &str) -> ModalResult<magic_vocabulary::logic::Effect> {}

    pub(crate) fn damage_phrase(input: &mut &str) -> ModalResult<magic_vocabulary::logic::Effect> {}

    pub(crate) fn it_deals(input: &mut &str) -> ModalResult<magic_vocabulary::logic::Effect> {}

    pub(crate) fn you_may_have_it_deal(
        input: &mut &str,
    ) -> ModalResult<magic_vocabulary::logic::Effect> {
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;

    use magic_vocabulary::THIS;

    use crate::grammar;

    #[test]
    fn test_usage() {
        let line = grammar::ability_line::AbilityLine::from_card_line(
            "Spore Crawler",
            "When this creature dies, draw a card.",
        );
        assert_eq!(line.as_str(), "When ~ dies, draw a card.");
        assert_eq!(
            line.abilities().expect("spore crawler parses"),
            [card_text::when(
                THIS.provided(magic_vocabulary::DIE),
                |_| { card_text::draw(1) }
            )]
        );
    }

    #[test]
    fn whenever_lines_keep_their_reference_trigger_word() {
        let line = grammar::ability_line::AbilityLine::from_card_line(
            "Borderland Marauder",
            "Whenever this creature attacks, it gets +2/+0 until end of turn.",
        );
        assert_eq!(
            line.as_str(),
            "Whenever ~ attacks, it gets +2/+0 until end of turn."
        );
        assert_eq!(
            line.abilities().expect("marauder parses"),
            [card_text::whenever(
                THIS.provided(magic_vocabulary::ATTACK),
                |_| THIS
                    .get(magic_vocabulary::terms::PowerToughness {
                        power: 2,
                        toughness: 0
                    })
                    .until_end_of_turn()
            )]
        );
    }
}
