use crate::logic;
use crate::terms;

/// Secretly chosen names (702.106a, 702.106f), built by
/// `secretly_choose_names(1).when_put_into(COMMAND_ZONE).face_down()`.
///
/// “As you put this conspiracy card into the command zone, turn it face down and
/// secretly choose a card name.” Carried as data, not a rule change or a cost: the
/// choice is made as the card is
/// put into the command zone at the start of the game (905.4, 315.2), before any
/// priority, and in this engine that placement is the `MockGame` setup’s
/// `.hidden_agenda(..)` / `.double_agenda(..)` answer, which records the chosen
/// names on the card (`HiddenAgendaNames`). The placement reads this written
/// carrier — how many names, whether face down, and into which zone — never the
/// keyword’s id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SecretlyChosenNames {
    /// 702.106a: one card name chosen; 702.106f: two different cards named rather than one.
    pub count: u32,
    /// The zone the card is secretly named as it is put into it (702.106a: the
    /// command zone).
    pub when_put_into: Option<terms::ZoneName>,
    /// 702.106a: “turn it face down”.
    pub face_down: bool,
}

impl SecretlyChosenNames {
    /// 702.106a: the choice is made as the card is put into the command zone.
    #[must_use]
    pub fn when_put_into(mut self, zone: impl Into<terms::ZoneName>) -> Self {
        self.when_put_into = Some(zone.into());
        self
    }

    /// 702.106a: “turn it face down” as it is put into the zone.
    #[must_use]
    pub const fn face_down(mut self) -> Self {
        self.face_down = true;
        self
    }
}

#[rustfmt::skip]
impl From<logic::SecretlyChosenNames> for terms::Modification {
    fn from(names: logic::SecretlyChosenNames) -> Self {
        Self::SecretlyChosenNames(Box::new(names))
    }
}

#[cfg(test)]
mod tests {
    use crate::COMMAND_ZONE;
    use crate::card_text::secretly_choose_names;
    use crate::logic::SecretlyChosenNames;
    use crate::terms;

    #[test]
    fn test_usage() {
        let builder = SecretlyChosenNames {
            count: 1,
            when_put_into: None,
            face_down: false,
        };
        assert_eq!(builder.count, 1);
        assert_eq!(builder.when_put_into, None);
        assert!(!builder.face_down);
        assert_eq!(
            secretly_choose_names(1).when_put_into(COMMAND_ZONE).face_down(),
            SecretlyChosenNames {
                count: 1,
                when_put_into: Some(terms::ZoneName::Command),
                face_down: true,
            },
            "702.106a: as you put this conspiracy card into the command zone, turn it face down and secretly choose a card name"
        );
        assert_eq!(
            secretly_choose_names(2).when_put_into(COMMAND_ZONE).face_down().count,
            2,
            "702.106f: secretly name two different cards rather than one"
        );
        assert_eq!(
            terms::Modification::from(secretly_choose_names(1)),
            terms::Modification::SecretlyChosenNames(Box::new(secretly_choose_names(1)))
        );
    }
}
