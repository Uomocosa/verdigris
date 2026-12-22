use crate::prelude::*;

/// 702.50a
///
/// Epic represents two spell abilities, one of which creates a delayed triggered
/// ability. “Epic” means “For the rest of the game, you can’t cast spells,” and “At the
/// beginning of each of your upkeeps for the rest of the game, copy this spell except for
/// its epic ability. If the spell has any targets, you may choose new targets for the
/// copy.” See rule 707.10.
///
/// # Restates
///
/// 702.50b A player can’t cast spells once a spell with epic they control resolves, but
/// effects (such as the epic ability itself) can still put copies of spells onto the stack.
///
/// # Notes
///
/// Epic is a marker keyword here: when a spell with epic resolves, `r702_50a_epic` in the
/// rule engine gives its controller the [`EPIC`] designation for the rest of the game (the
/// can't-cast restriction in `__restrictions__/r601_2a_cast.rs` reads it back) and creates
/// the delayed triggered ability [`epic_delayed`], which copies the spell at each of the
/// controller's upkeeps (603.7, 707.10). A copy of an epic spell has no epic ability
/// (“except for its epic ability”), so resolving the copy creates nothing new.
#[must_use]
pub fn epic() -> logic::Keyword {
    logic::Keyword::from_plain(ID, Vec::new)
}

const ID: terms::KeywordId = terms::KeywordId("702.50a/epic");

/// The player who has resolved a spell with epic holds this designation for the rest of
/// the game (702.50a: “For the rest of the game, you can’t cast spells”).
pub const EPIC: terms::Designation = terms::Designation("702.50a/epic");

/// 702.50a's “you can’t cast spells” restriction on the Cast event.
pub const CANT_CAST: logic::RestrictionId = logic::RestrictionId::rule("702.50a/cant-cast");

/// The delayed triggered ability epic creates (702.50a).
///
/// At the beginning of each of the controller's upkeeps for the rest of the game, copy
/// the epic spell (707.10). The copy is put on the stack by the copy engine, which asks
/// for new targets when the spell has any (707.10c).
#[must_use]
pub fn epic_delayed() -> terms::TriggeredAbility {
    at(beginning_of(UPKEEP).of(YOU), |_| {
        copy_spell(terms::SpellCopyCount::Once)
    })
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::epic;
    use super::epic_delayed;

    #[test]
    fn test_usage() {
        assert_eq!(epic().id, terms::KeywordId("702.50a/epic"));
        assert_eq!(epic().abilities(), Vec::<terms::Modification>::new());
        let delayed = epic_delayed();
        assert_eq!(
            delayed.event,
            terms::TriggerEvent::BeginningOfStep(
                crate::logic::Step::Upkeep,
                crate::logic::Players::You
            )
        );
        assert_eq!(
            delayed.effect.kind,
            terms::EffectKind::CopySpell {
                count: terms::SpellCopyCount::Once,
                for_player: terms::SpellCopyPlayer::Controller,
            }
        );
    }
}
