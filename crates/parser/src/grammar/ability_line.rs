use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use vocabulary::abilities;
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
    pub(crate) fn abilities(&self) -> Result<Vec<abilities::TriggeredAbility>, usize> { terminated(Self::ability_line, eof).parse(self.as_str()).map_err(|error| error.offset()) }
}

#[atomic_delegates]
impl AbilityLine {
    pub(crate) fn ability_line(input: &mut &str) -> ModalResult<Vec<abilities::TriggeredAbility>> {}

    pub(crate) fn trigger_event(input: &mut &str) -> ModalResult<Vec<abilities::TriggerEvent>> {}

    pub(crate) fn this_effect(input: &mut &str) -> ModalResult<vocabulary::effects::Effect> {}

    pub(crate) fn trigger_effect(input: &mut &str) -> ModalResult<vocabulary::effects::Effect> {}

    pub(crate) fn draw_phrase(input: &mut &str) -> ModalResult<vocabulary::effects::Effect> {}

    pub(crate) fn gain_life_phrase(input: &mut &str) -> ModalResult<vocabulary::effects::Effect> {}

    pub(crate) fn it_gets(input: &mut &str) -> ModalResult<vocabulary::effects::Effect> {}
}

#[cfg(test)]
mod tests {
    use vocabulary::THIS;
    use vocabulary::abilities;
    use vocabulary::effects;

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
            [abilities::when(THIS.dies(), effects::draw(1))]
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
            [abilities::whenever(
                THIS.attacks(),
                THIS.get(vocabulary::cards::PowerToughness {
                    power: 2,
                    toughness: 0
                })
            )]
        );
    }
}
