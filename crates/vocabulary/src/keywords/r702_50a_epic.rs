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
/// Both abilities are spell abilities (113.3a), written with [`spell_ability`]: the lock is a
/// lasting restriction on the controller (611.2a, `YOU.cant(..)`), and the second is a
/// recurring delayed triggered ability (603.7, a `BeginningOfStep` one is not consumed when it
/// first triggers, 603.7b) that copies the spell at each of the controller’s upkeeps. Its copy
/// leaves epic out (707.10, “except for its epic ability”), so a copy never locks its
/// controller nor copies again.
///
/// Difference from 702.50b: the lock is a restriction a permission can waive only where that
/// permission names the cast restriction; the rule states no exception at all.
#[must_use]
pub fn epic() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.50a/epic");

fn abilities() -> Vec<terms::Modification> {
    vec![
        spell_ability(YOU.cant(cast_spells()).for_the_rest_of_the_game()),
        spell_ability(
            at_each(beginning_of(UPKEEP).of(YOU), |_| {
                copy_spell(terms::SpellCopyCount::Once).except(&epic())
            })
            .for_the_rest_of_the_game(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::epic;

    #[test]
    fn test_usage() {
        assert_eq!(epic().id, terms::KeywordId("702.50a/epic"));
        assert_eq!(epic().abilities().len(), 2);
    }
}
