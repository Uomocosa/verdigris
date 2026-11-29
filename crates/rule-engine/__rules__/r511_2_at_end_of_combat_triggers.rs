use bevy::prelude::{Entity, MessageReader, MessageWriter};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::RESOLUTION_CAUSE;
use crate::effects;
use crate::events;
use crate::rules;
use crate::stack;

/// 511.2. Abilities that trigger “at end of combat” trigger as the end of combat step begins.
/// Effects that last “until end of combat” expire at the end of the combat phase.
///
/// # Notes
///
/// The trigger timing of the first sentence uses the shared step-trigger path: a card writes
/// `at(at_end_of_combat(), ..)`, which is a `BeginningOfStep(EndOfCombat, Players::All)` trigger,
/// and `r603_4_intervening_if` queues it when that step begins. This rule announces a generic
/// `destroy all <filter>` effect for every object matching the filter; `r701_8a_destroy` performs
/// each `Destroy` through the normal event pipeline. The second sentence (“until end of combat”
/// expiry) is implemented by `r500_5`.
pub fn r511_2_at_end_of_combat_triggers(
    mut resolutions: MessageReader<stack::Resolution>,
    mut destructions: MessageWriter<Attempt<events::Destroy>>,
    lookups: stack::ResolutionLookups,
    answers: rules::Rules,
) {
    for resolution in resolutions.read() {
        let spell = **resolution;
        let Ok(ability) = lookups.abilities.get(spell) else {
            continue;
        };
        let effects::EffectKind::DestroyAll(filter) = &ability.effect.kind else {
            continue;
        };
        let context = events::AbilityContext {
            spell_or_ability: spell,
        };
        let all: Vec<Entity> = answers
            .entities
            .iter()
            .filter(|entity| {
                answers
                    .in_zone
                    .get(entity.id())
                    .is_ok_and(|zone| answers.zones.contains(BATTLEFIELD, **zone))
                    && answers.eval(filter, &context, Some(entity.id()))
            })
            .map(|entity| entity.id())
            .collect();
        for permanent in all {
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
            P1.active().battlefield([KJELDORAN_FROSTBEAST]),
            P2.battlefield([WALL_OF_STONE, GRIZZLY_BEARS]),
        ]);
        let [frostbeast] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KJELDORAN_FROSTBEAST)?;
        let [wall] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([frostbeast]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(wall, frostbeast)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::EndOfCombat),
            p2.pass_to(turns::Step::EndOfCombat),
        ])?;
        game.pass_priority();
        assert!(game.trigger_sources().contains(&frostbeast.into()));
        game.play([p2.pass_priority(), p1.pass_priority()])?;

        assert!(game.moved(wall).to(GRAVEYARD).of(p2));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert_eq!(game.pt(frostbeast), Some(pt!(2, 4)));
        Ok(())
    }
}
