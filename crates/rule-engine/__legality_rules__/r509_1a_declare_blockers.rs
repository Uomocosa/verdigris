use frogmyr::rules;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality;
use crate::legality::relations::__frogmyr_relation_candidate;
use crate::legality::relations::__frogmyr_relation_has;
use crate::legality::relations::__frogmyr_relation_object;
use crate::legality::relations::__frogmyr_relation_violates;
use crate::legality::relations::__frogmyr_relation_waived;

const BLOCK: &str = events::DeclareBlocker::ID.0;
const CREATURE: &str = events::declare_blocker::CREATURE.card;
const CONTROLS: &str = events::declare_blocker::CONTROLS.card;
const UNTAPPED: &str = events::declare_blocker::UNTAPPED.card;
const IS_CREATURE: &str = legality::DatalogLegality::CREATURE;
const IS_ON_BATTLEFIELD: &str = legality::DatalogLegality::ON_BATTLEFIELD;
const IS_TAPPED: &str = legality::DatalogLegality::TAPPED;

/// 509.1a The defending player chooses which creatures they control, if any, will block. The
/// chosen creatures must be untapped and they can’t also be battles. For each of the chosen
/// creatures, the defending player chooses one creature for it to block that’s attacking that
/// player, a planeswalker they control, or a battle they protect.
///
/// # See also
///
/// 509.1b The defending player checks each creature they control to see whether it’s affected
/// by any restrictions (effects that say a creature can’t block, or that it can’t block unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// blockers is illegal.
///
/// 702.9b A creature with flying can’t be blocked except by creatures with flying and/or
/// reach. A creature with flying can block a creature with or without flying. (See rule 509,
/// “Declare Blockers Step,” and rule 702.17, “Reach.”)
///
/// 702.17b A creature with flying can’t be blocked except by creatures with flying and/or
/// reach. (See rule 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
pub fn r509_1a_declare_blockers() -> Vec<frogmyr::Rule> {
    rules![
        candidate(BLOCK, C, P) <- object(C), object(P);
        violates(BLOCK, C, P, CREATURE) <- candidate(BLOCK, C, P), !has(C, IS_CREATURE), !waived(BLOCK, C, P, CREATURE);
        violates(BLOCK, C, P, CONTROLS) <- candidate(BLOCK, C, P), !has(C, IS_ON_BATTLEFIELD), !waived(BLOCK, C, P, CONTROLS);
        violates(BLOCK, C, P, UNTAPPED) <- candidate(BLOCK, C, P), has(C, IS_TAPPED), !waived(BLOCK, C, P, UNTAPPED)
    ]
}
