use frogmyr::rules;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality::relations::__frogmyr_relation_candidate;
use crate::legality::relations::__frogmyr_relation_object;
use crate::legality::relations::__frogmyr_relation_player;

const BECOME_TARGET: &str = events::BecomeTarget::ID.0;

/// 601.2c The player announces their choice of an appropriate object or player for each target the
/// spell requires. A spell may require some targets only if an alternative or additional cost (such
/// as a kicker cost) or a particular mode was chosen for it; otherwise, the spell is cast as though
/// it did not require those targets. Similarly, a spell may require alternative targets only if an
/// alternative or additional cost was chosen for it. If the spell has a variable number of targets,
/// the player announces how many targets they will choose before they announce those targets. In
/// some cases, the number of targets will be defined by the spell’s text. Once the number of
/// targets the spell has is determined, that number doesn’t change, even if the information used to
/// determine the number of targets does. The same target can’t be chosen multiple times for any one
/// instance of the word “target” on the spell. However, if the spell uses the word “target” in
/// multiple places, the same object or player can be chosen once for each instance of the word
/// “target” (as long as it fits the targeting criteria). If any effects say that an object or
/// player must be chosen as a target, the player chooses targets so that they obey the maximum
/// possible number of such effects without violating any rules or effects that say that an object
/// or player can’t be chosen as a target. The chosen objects and/or players each become a target of
/// that spell. (Any abilities that trigger when those objects and/or players become the target of a
/// spell trigger at this point; they’ll wait to be put on the stack until the spell has finished
/// being cast.)
///
/// # See also
///
/// 702.11b “Hexproof” on a permanent means “This permanent can’t be the target of spells or
/// abilities your opponents control.”
///
/// This file stays hand-written `rules!` instead of `Restriction`s by design: `BecomeTarget`
/// has no restrictions, only this special `candidate` rule pairing a player target with an
/// object source, a shape the generic `candidate_for` (and therefore no `Condition`) can express.
pub fn r601_2c_become_target() -> Vec<frogmyr::Rule> {
    rules![
        candidate(BECOME_TARGET, C, S) <- player(C), object(S)
    ]
}

#[cfg(test)]
mod tests {
    use super::r601_2c_become_target;

    #[test]
    fn test_usage() {
        let rules = r601_2c_become_target();
        assert_eq!(rules.len(), 1);
        assert_eq!(*rules[0].head.rel, "candidate");
        assert!(
            rules[0].body.iter().any(|literal| match literal {
                frogmyr::Literal::Pos(atom) => *atom.rel == "player",
                _ => false,
            }),
            "a target can be a player, which has no object fact"
        );
        assert!(rules[0].body.iter().any(|literal| match literal {
            frogmyr::Literal::Pos(atom) => *atom.rel == "object",
            _ => false,
        }));
    }
}
