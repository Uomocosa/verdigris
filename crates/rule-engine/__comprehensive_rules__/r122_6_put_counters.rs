use std::collections::BTreeMap;

use crate::events;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::counters;
use crate::rules;
use crate::stack;

/// 122.6. Some spells and abilities refer to counters being put on an object. This refers to
/// putting counters on that object while it’s on the battlefield and also to an object that’s
/// given counters as it enters the battlefield.
///
/// # Notes
///
/// 122.6: a reader of "counters put on" must also match a battlefield `MoveToZone` with counters;
/// the chapter trigger (714.2b) does, with its entering branch on the move.
///
/// 122.6a: who puts entering counters is not modelled (the object's controller does).
///
/// Several puts onto one recipient that has no counters yet, in the same resolution step (for
/// example two toxic instances on one creature, 702.164b), are summed before the single `insert`:
/// `Commands` apply only after this system, so separate inserts would overwrite each other.
///
/// 714.2b: the chapter trigger reads the lore count after the put, so it fires when that
/// count is exactly its numeral — exact for the one counter at a time ordinary play puts
/// on. A put of several lore counters that crosses a numeral without landing on it (or
/// entering with more counters than the numeral) does not trigger that chapter; the
/// crossing form (“was less than N and became at least N”) needs a before/after condition.
///
/// The resolver runs in the settle pass, not the resolution-actions pipeline: 608.2c
/// settles between instructions, so a following instruction (for example a “then if”
/// condition, 608.2h) reads the counters after this put.
///
/// # See also
///
/// 714.2b “{rN}—[Effect]” means “When one or more lore counters are put onto this Saga, if
/// the number of lore counters on it was less than N and became at least N, [effect].”
pub fn r122_6_put_counters() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::PutCounters>::resolved_by((put_counters, push_counter_put_triggers).chain())
}

fn put_counters(
    mut given: MessageReader<Resolve<events::PutCounters>>,
    mut did_counters: MessageWriter<Did<events::PutCounters>>,
    mut commands: Commands,
    mut counted: Query<&mut counters::Counters>,
) {
    let mut fresh: BTreeMap<Entity, counters::Counters> = BTreeMap::new();
    for event in given.read() {
        if let Ok(mut held) = counted.get_mut(event.recipient) {
            held.add(event.kind, event.amount);
        } else {
            fresh.entry(event.recipient).or_default().add(event.kind, event.amount);
        }
        did_counters.write(Did(**event));
    }
    for (recipient, held) in fresh {
        commands.entity(recipient).insert(held);
    }
}

fn push_counter_put_triggers(
    mut given: MessageReader<Did<events::PutCounters>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for event in given.read() {
        count = count.saturating_add(1);
        queue.push_provided(&**event, sources.iter(), &answers);
    }
    bevy::log::trace!(target: "verdigris::603.2", event = "PutCounters", count, "detector");
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND, PLUS_ONE_PLUS_ONE};

    #[test]
    fn caress_of_phyrexia_gives_three_poison_counters() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([CARESS_OF_PHYREXIA]).mana_pool(mana![3, B, B]), P2]);
        let [caress] = game.player(p1).cards_in(HAND).exactly::<1>(CARESS_OF_PHYREXIA)?;
        game.play([
            p1.cast(caress).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;

        let mut expected = counters::Counters::default();
        expected.add(counters::POISON, 3);
        assert_eq!(game.get::<counters::Counters>(p2), Some(expected));
        assert!(
            game.did_rows::<events::PutCounters>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Int(3))
        );
        Ok(())
    }

    #[test]
    fn spike_feeder_enters_with_two_plus_one_plus_one_counters() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([SPIKE_FEEDER]).mana_pool(mana![1, G, G]), P2]);
        let [spike_feeder] = game.player(p1).cards_in(HAND).exactly::<1>(SPIKE_FEEDER)?;
        game.play([p1.cast(spike_feeder).pass_priority(), p2.pass_priority()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPIKE_FEEDER)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 2);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert_eq!(game.pt(entered), Some(crate::pt!(2, 2)));
        assert!(
            game.did_rows::<events::PutCounters>().is_empty(),
            "614.1c/122.6: the counters arrive with the move, not as a later PutCounters event"
        );
        Ok(())
    }

    #[test]
    fn tamiyo_cast_enters_with_five_loyalty_counters() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TAMIYO_COMPLEATED_SAGE]).mana_pool(mana![2, G, G, U]),
            P2,
        ]);
        let [tamiyo] = game.player(p1).cards_in(HAND).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        let printed = game.get::<cards::CardDefinition>(tamiyo).unwrap();
        assert_eq!(
            printed.loyalty,
            Some(5),
            "306.5a: the loyalty of a planeswalker card not on the battlefield is equal to the number printed in its lower right corner"
        );
        game.play([
            p1.cast(tamiyo).choose_number(0).pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        let mut expected = counters::Counters::default();
        expected.add(magic_vocabulary::LOYALTY, 5);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(expected),
            "306.5b: a planeswalker enters with a number of loyalty counters on it equal to its printed loyalty number"
        );
        assert!(
            game.did_rows::<events::PutCounters>().is_empty(),
            "614.1c/122.6: the counters arrive with the move, not as a later PutCounters event"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*entered, false);
            assert_eq!(
                permanent.loyalty,
                Some(5),
                "306.5c: the loyalty of a planeswalker on the battlefield is equal to the number of loyalty counters on it"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn tamiyo_put_onto_the_battlefield_without_casting_enters_with_five_loyalty_counters()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([THE_MIND_STONE, TAMIYO_COMPLEATED_SAGE]).mana_pool(mana![5, W]),
            P2,
        ]);
        let [mind_stone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THE_MIND_STONE)?;
        let [tamiyo] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        game.play([
            p1.activate_ability(mind_stone.activated_ability()).pass_priority(),
            p2.pass_priority(),
        ])?;
        for _ in 0..200 {
            if game.target_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        game.play([TestPlayerActions::of(p1).targeting(tamiyo)])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;

        let [returned_tamiyo] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        let mut expected = counters::Counters::default();
        expected.add(magic_vocabulary::LOYALTY, 5);
        assert_eq!(
            game.get::<counters::Counters>(returned_tamiyo),
            Some(expected),
            "306.5b: put onto the battlefield without being cast, a planeswalker still enters with its printed loyalty"
        );
        Ok(())
    }

    #[test]
    fn a_creature_without_an_enters_with_ability_gets_no_counters() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.get::<counters::Counters>(entered).is_none());
        Ok(())
    }
}
