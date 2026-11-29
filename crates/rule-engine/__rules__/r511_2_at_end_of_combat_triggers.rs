use bevy::prelude::{Entity, MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::RESOLUTION_CAUSE;
use crate::cards;
use crate::effects;
use crate::events;
use crate::stack;

/// 511.2. Abilities that trigger “at end of combat” trigger as the end of combat step begins.
/// Effects that last “until end of combat” expire at the end of the combat phase.
///
/// # Notes
///
/// The trigger timing of the first sentence uses the shared step-trigger path: a card writes
/// `at(at_end_of_combat(), ..)`, which is a `BeginningOfStep(EndOfCombat, Players::All)` trigger,
/// and `r603_4_intervening_if` queues it when that step begins. This rule performs the effect.
/// The second sentence (“until end of combat” expiry) is not implemented here.
pub fn r511_2_at_end_of_combat_triggers(
    mut resolutions: MessageReader<stack::Resolution>,
    mut destructions: MessageWriter<Attempt<events::Destroy>>,
    lookups: stack::ResolutionLookups,
    blockers: Query<(Entity, &cards::Blocking)>,
) {
    for resolution in resolutions.read() {
        let spell = **resolution;
        let Ok(ability) = lookups.abilities.get(spell) else {
            continue;
        };
        let effects::EffectKind::DestroyAllBlockingOrBlockedBySource = ability.effect.kind else {
            continue;
        };
        let source = ability.source;
        let blocking: Vec<(Entity, Vec<Entity>)> =
            blockers.iter().map(|(entity, attackers)| (entity, attackers.attackers())).collect();
        let blockers_of_source = blocking
            .iter()
            .filter(|(_, attackers)| attackers.contains(&source))
            .map(|(blocker, _)| *blocker);
        let blocked_by_source = blocking
            .iter()
            .find(|(entity, _)| *entity == source)
            .into_iter()
            .flat_map(|(_, attackers)| attackers.iter().copied());
        for permanent in blockers_of_source.chain(blocked_by_source) {
            destructions.write(Attempt(events::Destroy {
                permanent,
                cause: RESOLUTION_CAUSE,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn destroying_a_blocker_at_end_of_combat() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Untap).players([
            P1.battlefield([KJELDORAN_FROSTBEAST]),
            P2.active().battlefield([GRIZZLY_BEARS]),
        ]);
        let [frostbeast] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KJELDORAN_FROSTBEAST)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.declare_attackers([bears]),
        ])?;
        game.play([
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_priority(),
            p1.declare_blockers([(frostbeast, bears)]),
        ])?;
        game.play([
            p2.pass_to(turns::Step::EndOfCombat),
            p1.pass_to(turns::Step::EndOfCombat),
        ])?;
        game.pass_priority();
        assert!(game.trigger_sources().contains(&frostbeast.into()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.pt(frostbeast), Some(pt!(2, 4)));
        Ok(())
    }
}
