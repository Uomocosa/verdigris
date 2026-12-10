use crate::prelude::*;

/// 702.89a Umbra armor is a static ability that appears on some Auras. “Umbra armor” means “If
/// enchanted permanent would be destroyed, instead remove all damage marked on it and destroy
/// this Aura.”
///
/// # See also
///
/// 702.89b Some older cards were printed with the ability “totem armor” or referenced that
/// ability. The text of these cards has been updated in the Oracle card reference to refer to
/// umbra armor instead.
///
/// 701.8b The only ways a permanent can be destroyed are as a result of an effect that uses the
/// word “destroy” or as a result of the state-based actions that check for lethal damage (see rule
/// 704.5g) or damage from a source with deathtouch (see rule 704.5h). If a permanent is put into
/// its owner’s graveyard for any other reason, it hasn’t been “destroyed.”
///
/// 704.5g If a creature has toughness greater than 0, it has damage marked on it, and the total
/// damage marked on it is greater than or equal to its toughness, that creature has been dealt
/// lethal damage and is destroyed. Regeneration can replace this event.
///
/// 614.6. If an event is replaced, it never happens. A modified event occurs instead, which may in
/// turn trigger abilities. Note that the modified event may contain instructions that can’t be
/// carried out, in which case the impossible instruction is simply ignored.
///
/// 120.6. Damage marked on a creature remains until the cleanup step, even if that permanent stops
/// being a creature. If the total damage marked on a creature is greater than or equal to its
/// toughness, that creature has been dealt lethal damage and is destroyed as a state-based action
/// (see rule 704). All damage marked on a permanent is removed when it regenerates (see rule
/// 701.19, “Regenerate”) and during the cleanup step (see rule 514.2).
///
/// 702.12b A permanent with indestructible can’t be destroyed. Such permanents aren’t destroyed by
/// lethal damage, and they ignore the state-based action that checks for lethal damage (see rule
/// 704.5g).
///
/// # Notes
///
/// Scryfall's Hyena Umbra rulings: umbra armor applies no matter why the enchanted creature would
/// be destroyed; it is not regeneration, so “can't be regenerated” does not stop it; and with an
/// indestructible creature it does nothing because it never has to.
#[must_use]
pub fn umbra_armor() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.89/umbra-armor");

fn abilities() -> Vec<terms::Modification> {
    modifications![if_a(enchanted_permanent()).would(DESTROY).instead(vec![
        remove_all_damage(terms::ArgRef::Arg(events::Destroy::PERMANENT)),
        destroy(THIS),
    ])]
}
