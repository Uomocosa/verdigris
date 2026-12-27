use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use std::sync::Arc;

/// A card's whole text box and this ability's position in it.
///
/// A keyword ability reads it by asking for a `CardText` parameter; the card never
/// passes it. Backup reads "the non-backup abilities of this creature printed below
/// this one" (702.165a) through it.
///
/// The position is worked out from which occurrence of the keyword this is when the
/// card's keywords are read from its current definition
/// (`CardDefinition::keywords`), never stored from the printed card and never passed
/// by the card: a copy or a cast form reads its own current text. A keyword gained
/// by an effect has no text (`CardText::default`): its `all`/`above`/`below` are
/// empty, so a granted backup gives its counters and nothing else (702.165c). Keywords
/// a copy effect adds are likewise not part of this text (`CardFace::added_keywords`,
/// 707.2), so `below()` never returns them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardText {
    pub(crate) text: Arc<Vec<logic::Ability>>,
    pub(crate) index: usize,
}

impl Default for CardText {
    fn default() -> Self {
        Self {
            text: Arc::new(Vec::new()),
            index: usize::MAX,
        }
    }
}

impl CardText {
    /// This ability's text at `index` in `text`, as read from a card's current
    /// definition.
    #[must_use]
    pub(crate) const fn at(text: Arc<Vec<logic::Ability>>, index: usize) -> Self {
        Self { text, index }
    }
}

#[rustfmt::skip]
impl CardText {
    /// The whole text box, in printed order.
    #[must_use]
    pub fn all(&self) -> terms::Abilities { terms::Abilities((*self.text).clone()) }
}

/// A list of abilities, as read from a card's text (`CardText::below`).
///
/// `except` leaves one keyword out ("the non-backup abilities … printed below this
/// one", 702.165a); a list is gained as one `GainAbilities` list (613.1f).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Abilities(pub Vec<logic::Ability>);

impl logic::Gains for Abilities {
    fn gain_kind(self) -> terms::EffectKind {
        let Self(abilities) = self;
        let layered = terms::Layered::GainAbilities(abilities);
        terms::EffectKind::ApplyModification(terms::Modification::Characteristic(layered))
    }
}

#[atomic_delegates]
impl Abilities {
    /// This list with every instance of the named keyword left out, whatever its
    /// parameters: `except(backup)` names the constructor as written on the card.
    #[must_use]
    pub fn except<Args>(self, keyword: impl logic::KeywordConstructor<Args>) -> Self {}
}

#[atomic_delegates]
impl CardText {
    /// The abilities printed above this one, in printed order.
    #[must_use]
    pub fn above(&self) -> terms::Abilities {}

    /// The abilities printed below this one, in printed order: still part of this
    /// object's text, before any effect changes it.
    #[must_use]
    pub fn below(&self) -> terms::Abilities {}

    /// This text with the abilities no longer on this object left out: a keyword an
    /// ability-removing effect removed (613.1f, `Layered::LoseKeyword`) is not read
    /// here, so `below()` grants only what the creature still has (702.165a "of this
    /// creature"). Non-keyword abilities cannot be removed one at a time today, so
    /// they are always kept. The layers trim a keyword's text to this before expanding
    /// its abilities, so "still on this object" is part of reading `below()`, not a
    /// separate step in the keyword's body.
    #[must_use]
    pub fn still_on(&self, present: &[logic::Keyword]) -> Self {}
}

#[cfg(test)]
mod tests {
    use super::CardText;
    use crate::keywords;
    use crate::logic;
    use crate::terms;
    use std::sync::Arc;

    #[test]
    fn test_usage() {
        let text = Arc::new(vec![
            logic::Ability::from(keywords::vigilance()),
            logic::Ability::from(keywords::backup(1)),
            logic::Ability::from(keywords::trample()),
        ]);
        let at_backup = CardText::at(text.clone(), 1);
        assert_eq!(at_backup.all(), terms::Abilities((*text).clone()));
        assert_eq!(
            at_backup.above(),
            terms::Abilities(vec![logic::Ability::from(keywords::vigilance())])
        );
        assert_eq!(
            at_backup.below(),
            terms::Abilities(vec![logic::Ability::from(keywords::trample())])
        );
        assert_eq!(
            at_backup.below().except(keywords::backup),
            terms::Abilities(vec![logic::Ability::from(keywords::trample())]),
            "702.165a: the non-backup abilities printed below this one"
        );
        let two_backups = CardText::at(
            Arc::new(vec![
                logic::Ability::from(keywords::backup(1)),
                logic::Ability::from(keywords::vigilance()),
                logic::Ability::from(keywords::backup(2)),
            ]),
            0,
        );
        assert_eq!(
            two_backups.below().except(keywords::backup),
            terms::Abilities(vec![logic::Ability::from(keywords::vigilance())]),
            "except leaves out every instance of the keyword, whatever its parameters"
        );
        assert_eq!(
            two_backups.below().except(keywords::vigilance),
            terms::Abilities(vec![logic::Ability::from(keywords::backup(2))]),
            "except takes any keyword constructor as written"
        );
        let none = CardText::default();
        assert_eq!(none.all(), terms::Abilities(Vec::<logic::Ability>::new()));
        assert_eq!(none.above(), terms::Abilities(Vec::<logic::Ability>::new()));
        assert_eq!(none.below(), terms::Abilities(Vec::<logic::Ability>::new()));
    }
}
