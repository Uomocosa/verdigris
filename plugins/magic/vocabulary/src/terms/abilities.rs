use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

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
    /// parameters: `except(BACKUP)` names the keyword by its constant.
    #[must_use]
    pub fn except(self, keyword: terms::KeywordId) -> Self {}
}
