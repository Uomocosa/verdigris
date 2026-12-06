use bevy::prelude::{MessageReader, MessageWriter};

use crate::Attempt;
use crate::events;
use crate::rules;
use crate::stack;

/// 511.2. Abilities that trigger “at end of combat” trigger as the end of combat step begins.
/// Effects that last “until end of combat” expire at the end of the combat phase.
///
/// # Notes
///
/// The trigger timing of the first sentence uses the shared step-trigger path: a card writes
/// `at(at_end_of_combat(), |_| ..)`, which is a `BeginningOfStep(EndOfCombat, Players::All)`
/// trigger, and `r603_4_intervening_if` queues it when that step begins. The second sentence
/// (“until end of combat” expiry) is implemented by `r500_5`. A `destroy all <filter>` effect
/// resolves in `r608_2_r608_2c_resolve`, which announces a `Destroy` for each matching permanent
/// and lets
/// `r701_8a_destroy` move it to its owner’s graveyard. This rule needs no system of its own;
/// VRDG002 requires one `pub fn` named after the file, so the function below is inert.
pub fn r511_2_at_end_of_combat_triggers(
    mut resolutions: MessageReader<stack::Resolution>,
    _destructions: MessageWriter<Attempt<events::Destroy>>,
    _lookups: stack::ResolutionLookups,
    _answers: rules::Rules,
) {
    for _ in resolutions.read() {}
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::actions;
    use crate::keywords;
    use crate::pt;
    use crate::rules;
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
        game.pass_priority()?;
        assert!(game.trigger_sources().contains(&frostbeast.into()));
        game.play([p2.pass_priority(), p1.pass_priority()])?;

        assert!(game.moved(wall).to(GRAVEYARD).of(p2));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert_eq!(game.pt(frostbeast), Some(pt!(2, 4)));
        Ok(())
    }

    #[test]
    fn a_decayed_creature_cant_block() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([DECAYED_ZOMBIE_TOKEN]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [zombie] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
        ])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: zombie.into(),
            attacker: bears.into(),
        }];
        game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotBlock {
                assignments,
                why: vec![actions::DeclarationWhy {
                    creature: Some(zombie.into()),
                    why: rules::Why::Restriction(keywords::decayed::CANT_BLOCK),
                }],
            })
        );
        Ok(())
    }
}
