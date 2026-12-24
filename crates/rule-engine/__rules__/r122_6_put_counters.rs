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
    use crate::pt;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND, PLUS_ONE_PLUS_ONE};

    const SERVO_TOKEN: Card = Card {
        name: TestCardName("Servo Token"),
        definition: || {
            vocabulary::card_text::cards::token([])
                .artifact()
                .creature(pt!(1, 1))
                .subtype(vocabulary::SERVO)
        },
    };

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
        expected.add(vocabulary::LOYALTY, 5);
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
    fn tamiyo_cast_paying_life_for_the_phyrexian_symbol_enters_with_two_fewer_loyalty_counters()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TAMIYO_COMPLEATED_SAGE]).mana_pool(mana![2, G, U]),
            P2,
        ]);
        let [tamiyo] = game.player(p1).cards_in(HAND).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        game.play([p1.cast(tamiyo).pass_priority(), p2.pass_priority()])?;

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        let mut expected = counters::Counters::default();
        expected.add(vocabulary::LOYALTY, 3);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(expected),
            "702.150a: compleated enters with that many loyalty counters minus two for each Phyrexian mana symbol paid with life"
        );
        assert_eq!(
            game.life(p1),
            18,
            "107.4f: the Phyrexian symbol was paid with 2 life"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "601.2h: the rest of the cost is paid with mana"
        );
        Ok(())
    }

    #[test]
    fn tamiyo_cast_announcing_life_for_the_hybrid_phyrexian_symbol_enters_with_three_loyalty()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TAMIYO_COMPLEATED_SAGE]).mana_pool(mana![2, G, G, U]),
            P2,
        ]);
        let [tamiyo] = game.player(p1).cards_in(HAND).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        game.play([
            p1.cast(tamiyo).choose_number(1).pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAMIYO_COMPLEATED_SAGE)?;
        let mut expected = counters::Counters::default();
        expected.add(vocabulary::LOYALTY, 3);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(expected),
            "702.150a/107.4f: even with the mana in the pool, paying life for the hybrid Phyrexian symbol takes two loyalty counters off"
        );
        assert_eq!(game.life(p1), 18);
        assert_eq!(
            game.mana_pool(p1),
            mana![G],
            "601.2h: the rest of the cost is paid with mana"
        );
        Ok(())
    }

    #[test]
    fn nissa_cast_paying_life_for_both_phyrexian_symbols_enters_with_four_fewer_loyalty()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([NISSA_ASCENDED_ANIMIST]).mana_pool(mana![3, G, G, G, G]),
            P2,
        ]);
        let [nissa] = game.player(p1).cards_in(HAND).exactly::<1>(NISSA_ASCENDED_ANIMIST)?;
        game.play([
            p1.cast(nissa).choose_number(2).pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NISSA_ASCENDED_ANIMIST)?;
        let mut expected = counters::Counters::default();
        expected.add(vocabulary::LOYALTY, 3);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(expected),
            "702.150a: minus two loyalty counters for each of the two Phyrexian symbols paid with life"
        );
        assert_eq!(
            game.life(p1),
            16,
            "107.4f: 2 life for each Phyrexian symbol"
        );
        assert_eq!(game.mana_pool(p1), mana![G, G]);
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
        expected.add(vocabulary::LOYALTY, 5);
        assert_eq!(
            game.get::<counters::Counters>(returned_tamiyo),
            Some(expected),
            "306.5b: put onto the battlefield without being cast, a planeswalker still enters with its printed loyalty"
        );
        Ok(())
    }

    #[test]
    fn graft_moves_a_counter_onto_an_entering_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIMIC_INITIATE, GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
            P2,
        ]);
        let [initiate_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIMIC_INITIATE)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(initiate_card).pass_priority(), p2.pass_priority()])?;
        let [initiate] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIMIC_INITIATE)?;
        let mut one_counter = counters::Counters::default();
        one_counter.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(
            game.get::<counters::Counters>(initiate),
            Some(one_counter.clone())
        );

        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.stack().count(), 1);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.pass_priority()?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(game.get::<counters::Counters>(entered), Some(one_counter));
        assert!(
            game.get::<counters::Counters>(initiate)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );
        assert!(game.player(p1).cards_in(GRAVEYARD).has(SIMIC_INITIATE));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIMIC_INITIATE, GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
            P2,
        ]);
        let [initiate_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIMIC_INITIATE)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(initiate_card).pass_priority(), p2.pass_priority()])?;
        let [initiate] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIMIC_INITIATE)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(
            game.get::<counters::Counters>(entered)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );
        assert_eq!(
            game.get::<counters::Counters>(initiate).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        assert!(game.card(initiate).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn fabricate_puts_a_counter_instead_of_a_servo_when_accepted() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GLINT_SLEEVE_ARTISAN]).mana_pool(mana![2, W]), P2]);
        let [artisan] = game.player(p1).cards_in(HAND).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
        game.play([p1.cast(artisan).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 1);
        Ok(())
    }

    #[test]
    fn fabricate_creates_a_servo_instead_of_a_counter_when_declined() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GLINT_SLEEVE_ARTISAN]).mana_pool(mana![2, W]), P2]);
        let [artisan] = game.player(p1).cards_in(HAND).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
        game.play([p1.cast(artisan).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
        assert_eq!(game.get::<counters::Counters>(entered), None);
        let [servo] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SERVO_TOKEN)?;
        assert!(game.has::<cards::Token>(servo));
        assert_eq!(game.pt(servo), Some(crate::pt!(1, 1)));
        Ok(())
    }

    #[test]
    fn fabricate_creates_a_servo_when_the_permanent_left_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GLINT_SLEEVE_ARTISAN]).mana_pool(mana![2, W]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [artisan] = game.player(p1).cards_in(HAND).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(artisan).pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
        game.play([p1.pass_priority()])?;
        game.play([
            p2.cast(bolt).targeting(entered).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(entered).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.pending_choice().is_none());
        assert_eq!(game.get::<counters::Counters>(entered), None);
        let [servo] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SERVO_TOKEN)?;
        assert_eq!(game.pt(servo), Some(crate::pt!(1, 1)));
        Ok(())
    }

    #[test]
    fn bloodthirst_enters_with_counters_only_after_damage_to_an_opponent() -> TestResult {
        for damage_first in [true, false] {
            let (mut game, [p1, p2]) = MockGame::new([
                P1.hand([GOREHORN_MINOTAURS, LIGHTNING_BOLT]).mana_pool(mana![2, R, R, R]),
                P2,
            ]);
            let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
            let [minotaurs] = game.player(p1).cards_in(HAND).exactly::<1>(GOREHORN_MINOTAURS)?;
            if damage_first {
                game.play([
                    p1.cast(bolt).targeting(p2).pass_priority(),
                    p2.pass_priority(),
                    p1.cast(minotaurs).pass_priority(),
                    p2.pass_priority(),
                ])?;
            } else {
                game.play([p1.cast(minotaurs).pass_priority(), p2.pass_priority()])?;
            }
            let [entered] =
                game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOREHORN_MINOTAURS)?;
            let mut expected = counters::Counters::default();
            if damage_first {
                expected.add(PLUS_ONE_PLUS_ONE, 2);
                assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
            } else {
                assert_eq!(game.get::<counters::Counters>(entered), None);
            }
        }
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

    #[test]
    fn vanishing_keyword_enters_with_time_counters() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([WANING_WURM]).mana_pool(mana![3, B]), P2]);
        let [waning_wurm] = game.player(p1).cards_in(HAND).exactly::<1>(WANING_WURM)?;
        game.play([p1.cast(waning_wurm).pass_priority(), p2.pass_priority()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WANING_WURM)?;
        let mut time = counters::Counters::default();
        time.add(vocabulary::TIME, 2);
        assert_eq!(game.get::<counters::Counters>(entered), Some(time));
        assert!(
            game.did_rows::<events::PutCounters>().is_empty(),
            "614.1c/122.6: the counters arrive with the move, not as a later PutCounters event"
        );
        Ok(())
    }

    #[test]
    fn sunburst_creature_enters_with_a_plus_one_plus_one_counter_per_color_spent() -> TestResult {
        for (pool, expected) in [(mana![5], 0), (mana![W, U, 3], 2), (mana![W, U, B, 2], 3)] {
            let (mut game, [p1, p2]) =
                MockGame::new([P1.hand([SKYREACH_MANTA]).mana_pool(pool), P2]);
            let [manta] = game.player(p1).cards_in(HAND).exactly::<1>(SKYREACH_MANTA)?;
            game.play([p1.cast(manta).pass_priority(), p2.pass_priority()])?;

            if expected == 0 {
                game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(SKYREACH_MANTA)?;
                assert!(
                    game.player(p1).cards_in(GRAVEYARD).has(SKYREACH_MANTA),
                    "702.44b: no colored mana spent, so the 0/0 enters with no counters and dies"
                );
            } else {
                let [entered] =
                    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKYREACH_MANTA)?;
                let mut wanted = counters::Counters::default();
                wanted.add(PLUS_ONE_PLUS_ONE, expected);
                assert_eq!(
                    game.get::<counters::Counters>(entered),
                    Some(wanted),
                    "702.44a: a +1/+1 counter for each color of mana spent to cast it"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn sunburst_noncreature_enters_with_charge_counters_per_color_spent() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([CLEARWATER_GOBLET]).mana_pool(mana![W, U, 3]), P2]);
        let [goblet] = game.player(p1).cards_in(HAND).exactly::<1>(CLEARWATER_GOBLET)?;
        game.play([p1.cast(goblet).pass_priority(), p2.pass_priority()])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLEARWATER_GOBLET)?;
        let mut wanted = counters::Counters::default();
        wanted.add(vocabulary::CHARGE, 2);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(wanted),
            "702.44a: otherwise, a charge counter for each color of mana spent to cast it"
        );
        Ok(())
    }

    #[test]
    fn sunburst_entering_without_being_cast_gets_no_counters() -> TestResult {
        let (game, [p1, _p2]) = MockGame::new([P1.battlefield([CLEARWATER_GOBLET]), P2]);
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CLEARWATER_GOBLET)?;
        assert!(
            game.get::<counters::Counters>(entered).is_none(),
            "702.44b: sunburst adds counters only from the stack as a resolving spell"
        );
        Ok(())
    }

    #[test]
    fn ravenous_enters_with_x_counters_and_draws_a_card_at_five_or_more() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([JACKED_RABBIT]).mana_pool(mana![6, W]), P2]);
        let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
        game.play([
            p1.cast(rabbit).choose_number(5).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
        let mut wanted = counters::Counters::default();
        wanted.add(PLUS_ONE_PLUS_ONE, 5);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(wanted),
            "702.156a: ravenous enters with X +1/+1 counters on it"
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "601.2b: the announced X is paid as generic mana on top of the printed cost"
        );
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn ravenous_below_five_enters_with_counters_but_draws_no_card() -> TestResult {
        for (pool, announced, expected) in [(mana![5, W], 4, 4), (mana![1, W], 0, 0)] {
            let (mut game, [p1, p2]) =
                MockGame::new([P1.hand([JACKED_RABBIT]).mana_pool(pool), P2]);
            let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
            game.play([
                p1.cast(rabbit).choose_number(announced).pass_priority(),
                p2.pass_priority(),
                p1.pass_priority(),
                p2.pass_priority(),
            ])?;

            let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
            if expected == 0 {
                assert!(
                    game.get::<counters::Counters>(entered).is_none(),
                    "702.156a: X announced as 0 enters with no counters"
                );
            } else {
                let mut wanted = counters::Counters::default();
                wanted.add(PLUS_ONE_PLUS_ONE, expected);
                assert_eq!(
                    game.get::<counters::Counters>(entered),
                    Some(wanted),
                    "702.156a: ravenous enters with X +1/+1 counters on it"
                );
            }
            assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
            game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
        }
        Ok(())
    }

    #[test]
    fn ravenous_without_being_cast_enters_with_no_counters_and_no_draw() -> TestResult {
        let (game, [p1, _p2]) = MockGame::new([P1.battlefield([JACKED_RABBIT]), P2]);
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
        assert!(
            game.get::<counters::Counters>(entered).is_none(),
            "107.3m: unstated X for a permanent not cast is 0"
        );
        game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn ravenous_x_funded_only_by_mana_abilities() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LLANOWAR_ELVES, LLANOWAR_ELVES, LLANOWAR_ELVES])
                .hand([JACKED_RABBIT])
                .mana_pool(mana![W]),
            P2,
        ]);
        let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
        let [elves_1, elves_2, elves_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(LLANOWAR_ELVES)?;
        game.play([
            p1.cast(rabbit)
                .choose_number(2)
                .activate_ability(elves_1.mana_ability(cards::ManaType::from(cards::Color::Green)))
                .activate_ability(elves_2.mana_ability(cards::ManaType::from(cards::Color::Green)))
                .activate_ability(elves_3.mana_ability(cards::ManaType::from(cards::Color::Green)))
                .pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
        let mut wanted = counters::Counters::default();
        wanted.add(PLUS_ONE_PLUS_ONE, 2);
        assert_eq!(
            game.get::<counters::Counters>(entered),
            Some(wanted.clone())
        );
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "601.2g: the three Elves tapped for the announced X and the generic mana"
        );

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TUNDRA, LLANOWAR_ELVES, LLANOWAR_ELVES, LLANOWAR_ELVES])
                .hand([JACKED_RABBIT]),
            P2,
        ]);
        let [rabbit] = game.player(p1).cards_in(HAND).exactly::<1>(JACKED_RABBIT)?;
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
        let [elves_1, elves_2, elves_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(LLANOWAR_ELVES)?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        game.play([
            p1.cast(rabbit)
                .choose_number(2)
                .activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::White)))
                .activate_ability(elves_1.mana_ability(cards::ManaType::from(cards::Color::Green)))
                .activate_ability(elves_2.mana_ability(cards::ManaType::from(cards::Color::Green)))
                .activate_ability(elves_3.mana_ability(cards::ManaType::from(cards::Color::Green)))
                .pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACKED_RABBIT)?;
        assert_eq!(game.get::<counters::Counters>(entered), Some(wanted));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }
}
