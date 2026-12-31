use crate::events;
use bevy::prelude::{Commands, Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::cards;
use crate::damage;
use crate::rules;

const CAUSE: rules::EventId = rules::EventId("704.5h/deathtouch-damage");

/// 704.5h If a creature has toughness greater than 0, and it’s been dealt damage by a source with
/// deathtouch since the last time state-based actions were checked, that creature is destroyed.
/// Regeneration can replace this event.
pub fn r704_5h_deathtouch_damage(
    mut destructions: MessageWriter<Attempt<events::Destroy>>,
    mut commands: Commands,
    cards: Query<
        (Entity, &cards::EffectivePT, &damage::DealtByDeathtouch),
        With<cards::OnBattlefield>,
    >,
    marked: Query<Entity, With<damage::DealtByDeathtouch>>,
) {
    for creature in marked.iter() {
        commands.entity(creature).remove::<damage::DealtByDeathtouch>();
    }
    for (creature, effective, _) in cards.iter() {
        if effective.toughness > 0 {
            destructions.write(Attempt(events::Destroy {
                permanent: creature,
                cause: CAUSE,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    #[test]
    fn deathtouch_damage_destroys_a_larger_creature() -> TestResult {
        use crate::testing::deathtouch_damage_destroys_a_larger_creature as battle;
        battle::<MockGame>()
    }
}
