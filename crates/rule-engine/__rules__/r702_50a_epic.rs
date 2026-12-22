use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::STACK;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::keywords::epic::EPIC;

/// 702.50a
///
/// Epic represents two spell abilities, one of which creates a delayed triggered
/// ability. “Epic” means “For the rest of the game, you can’t cast spells,” and “At the
/// beginning of each of your upkeeps for the rest of the game, copy this spell except for
/// its epic ability. If the spell has any targets, you may choose new targets for the
/// copy.” See rule 707.10.
///
/// # See also
///
/// 702.50b A player can’t cast spells once a spell with epic they control resolves, but
/// effects (such as the epic ability itself) can still put copies of spells onto the stack.
///
/// 603.7. An effect may create a delayed triggered ability that can do something at a later
/// time. A delayed triggered ability will contain “when,” “whenever,” or “at,” although
/// that word won’t usually begin the ability.
///
/// 603.7b A delayed triggered ability will trigger only once—the next time its trigger
/// event occurs—unless it has a stated duration, such as “this turn.” If its trigger event
/// occurs more than once simultaneously and the ability doesn’t have a stated duration,
/// the controller of the delayed triggered ability chooses which event causes the ability
/// to trigger.
///
/// 603.7d If a spell creates a delayed triggered ability, the source of that delayed
/// triggered ability is that spell. The controller of that delayed triggered ability is
/// the player who controlled that spell as it resolved.
///
/// # Notes
///
/// Runs in the resolution pipeline where 702.131a runs, after the settle that performs
/// 608.2b's burial and before `r608_2_r608_2c_resolve` reads the spell's own effect: a
/// fizzled epic spell (“the spell doesn’t resolve”, 608.2b) is already in its owner's
/// graveyard and creates nothing, and a countered one never reaches a Resolution message
/// at all. A copy of an epic spell still carries the epic keyword in its definition
/// (707.10 copies the spell's characteristics), so this rule skips copies (`SpellCopy`):
/// “copy this spell except for its epic ability” (702.50a). The copy therefore never
/// creates a second delayed triggered ability and never re-locks its controller.
///
/// The delayed triggered ability is recurring (“at the beginning of each of your upkeeps
/// for the rest of the game”), so `r603_7_delayed_triggered_abilities` keeps a
/// `BeginningOfStep` delayed trigger pending instead of consuming it at its first upkeep
/// (603.7b's stated-duration exception). Its source is the epic spell itself (603.7d),
/// whose old entity keeps its definition and chosen target after `zones::move_object`,
/// so the copy engine can copy it from each upkeep exactly as it copies a countered
/// spell (707.10).
pub fn r702_50a_epic(
    mut resolutions: MessageReader<stack::Resolution>,
    mut designations: MessageWriter<Attempt<events::BecomeDesignation>>,
    mut commands: Commands,
    spells: Query<(&cards::Controller, &zones::InZone, Has<stack::SpellCopy>)>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    let resolving: Vec<Entity> = resolutions.read().map(|resolution| **resolution).collect();
    for spell in resolving {
        let Ok((controller, in_zone, is_copy)) = spells.get(spell) else {
            continue;
        };
        if is_copy || !zones.contains(STACK, **in_zone) {
            continue;
        }
        if !answers.characteristics(spell, false).keywords.contains(&keywords::epic()) {
            continue;
        }
        let controller_id = **controller;
        bevy::log::trace!(
            target: "verdigris::702.50a",
            ?spell,
            controller = ?controller_id,
            "702.50a: an epic spell is resolving; its controller can’t cast spells and the spell is copied at each upkeep"
        );
        designations.write(Attempt(events::BecomeDesignation {
            object: *controller_id,
            designation: EPIC,
            cause: rules::EventId("702.50a/epic"),
        }));
        commands.spawn(stack::DelayedTrigger {
            source: spell,
            controller: controller_id,
            ability: keywords::epic_delayed(),
            objects: vec![spell],
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn a_resolved_epic_spell_prevents_its_controller_from_casting_spells() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ENDLESS_SWARM, LIGHTNING_BOLT, GRIZZLY_BEARS]).mana_pool(mana![5, G, G, G, R]),
            P2,
        ]);
        let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.50a: the delayed triggered ability"
        );

        game.act(p1, actions::Action::cast(bolt.into()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: bolt.into() }),
            "702.50a: “For the rest of the game, you can’t cast spells”"
        );
        assert!(game.card(bolt).is_in(HAND).of(p1));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn an_epic_spell_is_copied_at_each_upkeep_without_a_second_epic_delayed_trigger() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ENDLESS_SWARM, GRIZZLY_BEARS, GRIZZLY_BEARS]).mana_pool(mana![5, G, G, G]),
            P2,
        ]);
        let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
        game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1
        );

        for _ in 0..200 {
            let turn = *game.turn();
            if turn.number == 3 && turn.step == turns::Step::Upkeep && turn.active == p1.id {
                break;
            }
            game.pass_priority_all()?;
        }
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.50a: the copy has no epic ability"
        );

        for _ in 0..200 {
            let turn = *game.turn();
            if turn.number == 5 && turn.step == turns::Step::Upkeep && turn.active == p1.id {
                break;
            }
            game.pass_priority_all()?;
        }
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.player(p1).cards_in(BATTLEFIELD).exactly::<7>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.50a: still the one delayed trigger"
        );
        Ok(())
    }

    #[test]
    fn a_countered_epic_spell_neither_locks_nor_copies_its_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ENDLESS_SWARM, LIGHTNING_BOLT]).mana_pool(mana![3, G, G, G, R, R, R]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(swarm).pass_priority()])?;
        let [swarm_on_stack] = game.stack().exactly::<1>(ENDLESS_SWARM)?;
        game.play([
            p2.cast(cancel).targeting(swarm_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            0,
            "702.50b: a countered spell never resolved"
        );
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            17,
            "the epic controller can still cast spells"
        );
        Ok(())
    }
}
