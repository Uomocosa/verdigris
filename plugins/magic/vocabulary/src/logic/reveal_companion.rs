use crate::logic;
use crate::terms;

/// “Reveal this card as your companion” (103.2b, 702.139a), written
/// `YOU.may(reveal_companion(condition))` in the companion keyword.
///
/// The reveal happens before the game begins (103.2b: “The revealed card
/// remains outside the game”), when no in-game pipeline runs, so this is
/// carried as data, not a spell or activated ability: `condition` is the
/// printed companion condition (“Companion—[Condition]”, 702.139a), which
/// the player’s starting deck must fulfil for the reveal to be allowed
/// (103.2b). The placement that puts the chosen card outside the game
/// before the game starts (a `MockGame` setup’s `.companion(..)`) reads
/// this written carrier, never the keyword’s id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct RevealCompanion {
    pub condition: logic::Condition,
}

#[rustfmt::skip]
impl logic::May for RevealCompanion {
    type Output = terms::Modification;

    fn may_by(self, _who: logic::You) -> Self::Output {
        self.into()
    }
}

impl From<RevealCompanion> for terms::Modification {
    fn from(reveal: RevealCompanion) -> Self {
        Self::RevealCompanion(Box::new(reveal))
    }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::card_text::reveal_companion;
    use crate::logic;
    use crate::terms;

    use super::RevealCompanion;

    #[test]
    fn test_usage() {
        let reveal = reveal_companion(logic::Condition::True);
        assert_eq!(reveal.condition, logic::Condition::True);
        assert_eq!(
            YOU.may(reveal_companion(logic::Condition::True)),
            terms::Modification::RevealCompanion(Box::new(RevealCompanion {
                condition: logic::Condition::True,
            })),
            "702.139a: before the game begins, you may reveal one card you own from \
             outside the game with a companion ability"
        );
        assert_eq!(
            terms::Modification::from(reveal),
            terms::Modification::RevealCompanion(Box::new(RevealCompanion {
                condition: logic::Condition::True,
            }))
        );
    }
}
