use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::BATTLEFIELD;
use crate::Did;
use crate::EXILE;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 603.2. Whenever a game event or game state matches a triggered ability’s trigger event, that
/// ability automatically triggers. The ability doesn’t do anything at this point.
///
/// 603.6a Enters-the-battlefield abilities trigger when a permanent enters the battlefield. These
/// are written, “When [this object] enters, . . . “ or “Whenever a [type] enters, . . .” Each time
/// an event puts one or more permanents onto the battlefield, all permanents on the battlefield
/// (including the newcomers) are checked for any enters-the-battlefield triggers that match the
/// event.
///
/// # See also
///
/// 603.10. Normally, objects that exist immediately after an event are checked to see if the event
/// matched any trigger conditions, and continuous effects that exist at that time are used to
/// determine what the trigger conditions are and what the objects involved in the event look like.
/// However, some triggered abilities are exceptions to this rule; the game “looks back in time” to
/// determine if those abilities trigger, using the existence of those abilities and the appearance
/// of objects immediately prior to the event. The list of exceptions is as follows:
pub fn r603_2_r603_6a_triggered_abilities(
    mut moved: MessageReader<Did<events::MoveToZone>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for entering in moved.read() {
        if answers.zones.contains(EXILE, entering.to) {
            count = count.saturating_add(1);
            let arrived = answers
                .entities
                .get(entering.object)
                .ok()
                .and_then(|found| found.get::<zones::LeftZone>().map(|left| **left))
                .unwrap_or(entering.object);
            let mut arrived_event = (**entering).clone();
            arrived_event.object = arrived;
            queue.push_provided(&arrived_event, [arrived], &answers);
        }
        if !answers.zones.contains(BATTLEFIELD, entering.to) {
            continue;
        }
        count = count.saturating_add(1);
        queue.push_provided(&**entering, sources.iter(), &answers);
    }
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "MoveToZone",
        count,
        "detector"
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::ORDER_TRIGGERS;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::actions;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn soul_warden_gains_life_when_another_creature_enters() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SOUL_WARDEN, AJANIS_PRIDEMATE])
                .hand([GRIZZLY_BEARS])
                .mana_pool(mana![1, G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [pridemate] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AJANIS_PRIDEMATE)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 20);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 21);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(pridemate).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn evolve_puts_a_counter_when_a_larger_creature_enters() -> TestResult {
        const CLOUDFIN_RAPTOR: Card = Card::from_reference(vocabulary::testing::CLOUDFIN_RAPTOR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CLOUDFIN_RAPTOR])
                .hand([GRIZZLY_BEARS, GRIZZLY_BEARS, GIANT_GROWTH])
                .mana_pool(mana![2, G, G, G]),
            P2,
        ]);
        let [raptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLOUDFIN_RAPTOR)?;
        let [bears, later_bears] = game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.stack().count(), 1);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(raptor).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        game.play([p1.cast(later_bears).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.stack().count(), 1);
        game.play([
            p1.cast(growth).targeting(raptor).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert_eq!(game.pt(raptor), Some(crate::pt!(+4, +5)));
        game.play([p2.pass_priority()])?;
        assert_eq!(game.stack().count(), 0);
        assert_eq!(
            game.get::<counters::Counters>(raptor).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn evolve_ignores_an_entering_creature_that_is_not_larger() -> TestResult {
        const CLOUDFIN_RAPTOR: Card = Card::from_reference(vocabulary::testing::CLOUDFIN_RAPTOR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CLOUDFIN_RAPTOR]).hand([CLOUDFIN_RAPTOR]).mana_pool(mana![U]),
            P2,
        ]);
        let [raptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLOUDFIN_RAPTOR)?;
        let [entering] = game.player(p1).cards_in(HAND).exactly::<1>(CLOUDFIN_RAPTOR)?;
        game.play([p1.cast(entering).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.get::<counters::Counters>(raptor)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );
        Ok(())
    }

    #[test]
    fn trigger_waits_on_the_stack_before_resolving() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SOUL_WARDEN]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 20);
        assert_eq!(game.stack().count(), 1);
        Ok(())
    }

    #[test]
    fn soul_warden_does_not_trigger_on_itself() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([SOUL_WARDEN]).mana_pool(mana![W]), P2]);
        let [warden] = game.player(p1).cards_in(HAND).exactly::<1>(SOUL_WARDEN)?;
        game.play([p1.cast(warden).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 20);
        assert_eq!(game.stack().count(), 0);
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(SOUL_WARDEN));
        Ok(())
    }

    #[test]
    fn soul_warden_triggers_for_an_opponents_creature() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([SOUL_WARDEN]),
                P2.active()
                    .battlefield([AJANIS_PRIDEMATE])
                    .hand([GRIZZLY_BEARS])
                    .mana_pool(mana![1, G]),
            ]);
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [pridemate] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(AJANIS_PRIDEMATE)?;
        game.play([p2.cast(bears).pass_priority(), p1.pass_priority()])?;
        assert_eq!(game.life(p1), 20);
        assert_eq!(game.life(p2), 20);
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert_eq!(game.life(p1), 21);
        assert_eq!(game.life(p2), 20);
        assert!(
            game.get::<counters::Counters>(pridemate)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );
        Ok(())
    }

    #[test]
    fn soul_warden_triggers_for_each_token_created_in_one_event() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SOUL_WARDEN]).hand([RAISE_THE_ALARM]).mana_pool(mana![1, W]),
            P2,
        ]);
        let [alarm] = game.player(p1).cards_in(HAND).exactly::<1>(RAISE_THE_ALARM)?;
        let [warden] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SOUL_WARDEN)?;
        game.play([p1.cast(alarm).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 20);
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order their triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2);
        assert_ne!(instances[0], instances[1]);
        for instance in &instances {
            let trigger = game.get::<stack::PendingTrigger>(*instance).unwrap();
            assert_eq!(trigger.source, Entity::from(warden));
        }
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 22);
        Ok(())
    }

    #[test]
    #[ignore = "needs two permanents (one Soul Warden) put onto the battlefield in one event: 603.6a"]
    fn soul_warden_sees_a_creature_entering_at_the_same_time() {}

    #[test]
    fn creature_that_dies_on_entering_still_triggers_soul_warden() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([SOUL_WARDEN]).hand([ENDLESS_ONE]), P2]);
        let [one] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_ONE)?;
        game.play([p1.cast(one).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 20);
        assert_eq!(game.stack().count(), 1);
        assert!(game.moved(one).to(GRAVEYARD).of(p1));
        assert!(
            game.did_rows::<events::MoveToZone>()
                .iter()
                .any(|row| row.arg == *events::MoveToZone::TO),
            "400.6: dying on entry is one move event; 400.7 gives the moved card a new entity"
        );
        let to_rows = game
            .did_rows::<events::MoveToZone>()
            .iter()
            .filter(|row| row.arg == *events::MoveToZone::TO)
            .count();
        assert_eq!(
            to_rows, 2,
            "400.6: both the entry and the death are move events"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 21);
        Ok(())
    }
}
