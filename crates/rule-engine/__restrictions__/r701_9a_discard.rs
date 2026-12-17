use frogmyr::rules;
use vocabulary::logic::event::Event;

use crate::datalog::relations::__frogmyr_relation_candidate;
use crate::datalog::relations::__frogmyr_relation_object;
use crate::datalog::relations::__frogmyr_relation_player;
use crate::events;

const DISCARD: &str = events::Discard::ID.0;

/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
///
/// This file stays hand-written `rules!` instead of `Restriction`s by design: `Discard`
/// has no restrictions, only this special `candidate` rule pairing an object card with a
/// player source, a shape the generic `candidate_for` (and therefore no `Condition`) can express.
pub fn r701_9a_discard() -> Vec<frogmyr::Rule> {
    rules![
        candidate(DISCARD, X, Y) <- object(X), player(Y)
    ]
}

#[cfg(test)]
mod tests {
    use super::r701_9a_discard;

    #[test]
    fn test_usage() {
        let rules = r701_9a_discard();
        assert_eq!(rules.len(), 1);
        assert_eq!(*rules[0].head.rel, "candidate");
        assert!(
            rules[0].body.iter().any(|literal| match literal {
                frogmyr::Literal::Pos(atom) => *atom.rel == "object",
                _ => false,
            }),
            "the discarded card is an object"
        );
        assert!(
            rules[0].body.iter().any(|literal| match literal {
                frogmyr::Literal::Pos(atom) => *atom.rel == "player",
                _ => false,
            }),
            "the discard source is the affected player, who has no object fact"
        );
    }
}
