use crate::events;
use std::collections::BTreeMap;

use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::DAMAGE_MARKED;
use crate::May;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::cards;
use crate::damage;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::rules::traits::then_announce_ext::ThenAnnounceExt;

/// 120.3e Damage dealt to a creature by a source with neither wither nor infect causes that much
/// damage to be marked on that creature.
///
/// # See also
///
/// 608.2h If an effect requires information from the game (such as the number of creatures on the
/// battlefield), the answer is determined only once, when the effect is applied. If the effect
/// requires information from a specific object, including the source of the ability itself, the
/// effect uses the current information of that object if it’s in the public zone it was expected to
/// be in; if it’s no longer in that zone, or if the effect has moved it from a public zone to a
/// hidden zone, the effect uses the object’s last known information. See rule 113.7a. If an
/// ability states that an object does something, it’s the object as it exists—or as it most
/// recently existed—that does it, not the ability.
///
/// # Notes
///
/// Several sources can deal damage to the same creature in one pass (510.2: simultaneously);
/// the pass accumulates per creature or each deferred insert would overwrite the last.
///
/// The deathtouch question names `DealDamage::SOURCE`; 608.2h uses that object’s last known
/// information when it has left the zone, so the check uses the look-back mode.
///
/// Only a creature gets this result: 120.3 says damage may have “one or more” of its
/// results, so a planeswalker that is not a creature gets 120.3c instead of the marking
/// (and of the wither/infect replacement) here, and one that is both gets both. The type
/// asked for is the one the permanent has now, effects included.
pub fn r120_3e_damage_to_a_creature(
    mut damage_dealt: MessageReader<Resolve<events::DealDamage>>,
    mut commands: Commands,
    mut asks: MessageWriter<May<events::DealDamage>>,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    players: players::Players,
    answers: rules::Rules,
    targets: Query<Option<&damage::Damage>>,
) {
    let mut marked_totals: BTreeMap<Entity, u32> = BTreeMap::new();
    for event in damage_dealt.read() {
        bevy::log::trace!(
            target: "verdigris::120.3e",
            recipient = ?event.recipient,
            amount = event.amount,
            "damage to a creature resolved"
        );
        if players.as_player(event.recipient).is_some() {
            continue;
        }
        if !answers.eval_card_type(cards::CardType::Creature, Some(event.recipient), false) {
            continue;
        }
        if let Some(then) = answers.replaced(DAMAGE_MARKED, &**event) {
            then.announce(
                &**event,
                &answers,
                &mut commands,
                &mut asks,
                &mut state_based_actions_performed,
            );
        } else {
            let marked = *marked_totals.entry(event.recipient).or_insert_with(|| {
                targets.get(event.recipient).ok().flatten().map_or(0, |damage| **damage)
            });
            let total = marked.saturating_add(event.amount);
            marked_totals.insert(event.recipient, total);
            commands.entity(event.recipient).insert(damage::Damage(total));
            if answers.eval_for_trigger(
                &rules::has_keyword(keywords::DEATHTOUCH).of(events::DealDamage::SOURCE),
                &**event,
                None,
            ) {
                commands.entity(event.recipient).insert(damage::DealtByDeathtouch);
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::testing::*;

    #[test]
    fn lightning_bolt_marks_damage_and_destroys_the_creature() -> TestResult {
        use crate::testing::lightning_bolt_marks_damage_and_destroys_the_creature as battle;
        battle::<MockGame>()
    }
}
