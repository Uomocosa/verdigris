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
    use crate::GRAVEYARD;

    use crate::BATTLEFIELD;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn deathtouch_damage_destroys_a_larger_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, rats)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(rats).to(GRAVEYARD).of(p1));
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        Ok(())
    }
}
