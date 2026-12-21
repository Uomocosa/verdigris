use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::BATTLEFIELD;
use crate::Did;
use crate::EXILE;
use crate::GRAVEYARD;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 603.6c Leaves-the-battlefield abilities trigger when a permanent moves from the battlefield to
/// another zone, or when a phased-in permanent leaves the game because its owner leaves the game.
/// These are written as, but aren’t limited to, “When [this object] leaves the battlefield, . . .”
/// or “Whenever [something] is put into a graveyard from the battlefield, . . . .” (See also rule
/// 603.10.) An ability that attempts to do something to the card that left the battlefield checks
/// for it only in the first zone that it went to. An ability that triggers when a card is put into
/// a certain zone “from anywhere” is never treated as a leaves-the-battlefield ability, even if an
/// object is put into that zone from the battlefield.
///
/// 700.4. The term dies means “is put into a graveyard from the battlefield.”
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
/// 400.7. An object that moves from one zone to another becomes a new object with no memory of,
/// or relation to, its previous existence. This rule has the following exceptions.
///
/// 603.10a Some zone-change triggers look back in time. These are leaves-the-battlefield abilities,
/// abilities that trigger when a card leaves a graveyard, and abilities that trigger when an object
/// that all players can see is put into a hand or library.
///
/// # Notes
///
/// The two `LastKnown` snapshots are the final shape. 704.3 says “the game checks for any of the
/// listed conditions for state-based actions, then performs all applicable state-based actions
/// simultaneously as a single event”. 603.10a says “Some zone-change triggers look back in time.
/// These are leaves-the-battlefield abilities, abilities that trigger when a card leaves a
/// graveyard, and abilities that trigger when an object that all players can see is put into a
/// hand or library”, and 603.10 says the game looks back “using the existence of those abilities
/// and the appearance of objects immediately prior to the event”.
///
/// `snapshot_last_known_before_state_based_actions` therefore runs at the head of
/// `StateBasedActions`, before any 704.5 check: simultaneous actions (704.3) must see the object as
/// it existed prior to the event. `snapshot_last_known_in_settle_events` fills only objects that
/// have no snapshot yet at the head of the settle pass, covering moves performed by 608.2c events.
/// Both freeze through `freeze_last_known_after_state_based_actions` only for `Added<LeftZone>`
/// objects, so a replaced or cancelled move leaves no stale `LastKnown`. `eval_for_trigger` reads
/// `LastKnown` for `Creature`/`OnBattlefield` when checking a trigger; resolution legality (608.2b)
/// still reads the live components. `Tapped`/`Token` stay live-only, a CR difference
/// because look back is limited to what `Characteristics` carries. 400.6 is one move event now:
/// this detector reads `Did<MoveToZone>` whose `from` is a battlefield zone, and the 603.10a
/// look-back mark comes from the trigger's definition (`DIE`/`LEAVE_THE_BATTLEFIELD`). It also
/// passes cards in a graveyard as sources (702.59a recover functions only there) and cards in
/// exile as sources (702.55c: a haunt card's haunted-dies trigger functions there); the 113.6b
/// functions-in gate asked by `push_provided` keeps every other graveyard and exile card's
/// abilities off.
pub fn r603_6c_r700_4_leaves_the_battlefield(
    mut moves: MessageReader<Did<events::MoveToZone>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    cards_in_graveyards: Query<(Entity, &zones::InZone), With<cards::CardDefinition>>,
    answers: rules::Rules,
) {
    let graveyard_cards: Vec<Entity> = cards_in_graveyards
        .iter()
        .filter(|(_, in_zone)| answers.zones.contains(GRAVEYARD, ***in_zone))
        .map(|(card, _)| card)
        .collect();
    let exiled_cards: Vec<Entity> = cards_in_graveyards
        .iter()
        .filter(|(_, in_zone)| answers.zones.contains(EXILE, ***in_zone))
        .map(|(card, _)| card)
        .collect();
    let leaves: Vec<events::MoveToZone> = moves
        .read()
        .filter(|moved| moved.from.is_some_and(|from| answers.zones.contains(BATTLEFIELD, from)))
        .map(|moved| (**moved).clone())
        .collect();
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "MoveToZone",
        count = leaves.len(),
        "detector"
    );
    for leave in &leaves {
        bevy::log::trace!(
            target: "verdigris::603.2",
            object = ?leave.object,
            from = ?leave.from,
            to = ?leave.to,
            "leave"
        );
        queue.push_provided(
            leave,
            sources
                .iter()
                .chain([leave.object])
                .chain(graveyard_cards.iter().copied())
                .chain(exiled_cards.iter().copied()),
            &answers,
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::Event;

    use crate::cards;
    use crate::counters;
    use crate::datalog;
    use crate::events;
    use crate::mana;
    use crate::mtds::solver::history_facts;
    use crate::pt;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;
    use crate::{
        BATTLEFIELD, EXILE, GRAVEYARD, HAND, LIBRARY, MINUS_ONE_MINUS_ONE, PLUS_ONE_PLUS_ONE, THIS,
    };

    #[test]
    fn spore_crawler_draws_a_card_when_it_dies() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([SPORE_CRAWLER, SAFEHOLD_ELITE, YOUNG_WOLF])
                    .library([LIGHTNING_BOLT, MURDER]),
                P2.active()
                    .hand([MURDER, MURDER, MURDER, MURDER, MURDER])
                    .mana_pool(mana![5, B, B, B, B, B, B, B, B, B, B]),
            ]);
        let [crawler] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPORE_CRAWLER)?;
        let [elite] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SAFEHOLD_ELITE)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(YOUNG_WOLF)?;
        let [
            murder,
            murder_elite,
            murder_returned,
            murder_wolf,
            murder_returned_wolf,
        ] = game.player(p2).cards_in(HAND).exactly::<5>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(crawler).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(crawler).to(GRAVEYARD).of(p1));
        assert!(
            !game.did_rows::<events::MoveToZone>().is_empty(),
            "400.6: one move event must settle inside the 117.5 loop"
        );
        assert!(
            game.did_rows::<events::Destroy>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*crawler).to_bits()))
        );
        assert!(game.player(p1).cards_in(LIBRARY).has(LIGHTNING_BOLT));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT));

        game.play([
            p2.cast(murder_elite).targeting(elite).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(elite).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SAFEHOLD_ELITE)?;
        assert!(game.moved(elite).to(BATTLEFIELD).of(p1));
        let mut expected = counters::Counters::default();
        expected.add(MINUS_ONE_MINUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(returned), Some(expected));
        let context = events::AbilityContext {
            spell_or_ability: *returned,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    !answers.eval(
                        &rules::counters(MINUS_ONE_MINUS_ONE).of(THIS).is(rules::Value(0).or_less()),
                        &context,
                        None,
                    ),
                    "603.10: a live permanent answers from its current counters, not a stale snapshot"
                );
            })
            .unwrap();

        game.play([
            p2.cast(murder_returned).targeting(returned).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(returned).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.trigger_sources().len(),
            0,
            "702.79a: persist must not trigger when the creature last existed with a -1/-1 counter"
        );
        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(SAFEHOLD_ELITE));

        game.play([
            p2.cast(murder_wolf).targeting(wolf).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(wolf).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        let [returned_wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(YOUNG_WOLF)?;
        assert!(game.moved(wolf).to(BATTLEFIELD).of(p1));
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(
            game.get::<counters::Counters>(returned_wolf),
            Some(expected)
        );

        game.play([
            p2.cast(murder_returned_wolf).targeting(returned_wolf).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(returned_wolf).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.trigger_sources().len(),
            0,
            "702.93a: undying must not trigger when the creature last existed with a +1/+1 counter"
        );
        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(YOUNG_WOLF));
        Ok(())
    }

    #[test]
    fn a_persist_return_is_not_a_second_burial() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([SAFEHOLD_ELITE]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [elite] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SAFEHOLD_ELITE)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(elite).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(elite).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.moved(elite).to(BATTLEFIELD).of(p1));
        assert!(
            game.did_rows::<events::PutCounters>().is_empty(),
            "614.1c/122.6: a persist counter is part of the return move, not a PutCounters event"
        );
        let (burials, return_zone) = game
            .read_rules(|answers, _legal| {
                let mut facts = Facts::default();
                history_facts(&answers.rules, p1.id, &mut facts);
                let history = answers.rules.history.single().expect("the game has a history");
                let return_seq = history
                    .happened_rows
                    .iter()
                    .filter(|row| row.event == *events::MoveToZone::ID)
                    .map(|row| row.seq)
                    .max()
                    .expect("the return was a move event");
                let burials = facts
                    .matching(
                        &datalog::Solver::DID_PUT_INTO_GRAVEYARD,
                        &[
                            Term::Var("T"),
                            Term::Val(Value::Int(i64::from(return_seq))),
                            Term::Var("O"),
                            Term::Var(datalog::Solver::X_VAR),
                        ],
                    )
                    .len();
                let return_zone = history
                    .was_rows
                    .iter()
                    .find(|was| was.seq == return_seq && was.characteristic == "Zone")
                    .map(|was| was.value);
                (burials, return_zone)
            })
            .expect("rules are readable in a MockGame");
        assert_eq!(
            burials, 0,
            "700.4: returning to the battlefield is not a burial"
        );
        assert_eq!(
            return_zone,
            Some(Value::Sym("Graveyard")),
            "400.6/603.10a: the Zone an object moved from is the event's from, not its current zone"
        );
        Ok(())
    }

    #[test]
    fn perilous_myr_deals_damage_to_the_chosen_target() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([PERILOUS_MYR]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(myr).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(myr).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([*p1, *p2])),
            "603.3d: the trigger's target is chosen as it goes on the stack, before priority"
        );
        game.play([p2.pass_priority()])?;
        assert_eq!(game.target_choice(), Some(pick(1).from([*p1, *p2])));
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 18);
        Ok(())
    }

    #[test]
    fn goblin_arsonist_deals_damage_only_if_its_controller_chooses() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([GOBLIN_ARSONIST]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [arsonist] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_ARSONIST)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(arsonist).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(arsonist).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority()])?;
        assert_eq!(game.target_choice(), Some(pick(1).from([*p1, *p2])));
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 20);
        game.play([p1.accept()])?;
        assert_eq!(game.life(p2), 19);
        assert_eq!(game.stack().count(), 0);

        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([GOBLIN_ARSONIST]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [arsonist] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_ARSONIST)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(arsonist).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 20);
        game.play([p1.decline()])?;
        assert_eq!(game.life(p2), 20);
        assert_eq!(game.stack().count(), 0);
        assert!(game.priority_player().is_some());
        Ok(())
    }

    #[test]
    fn test_last_stand_draws_when_it_dies_with_three_power() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([TEST_LAST_STAND]).library([LIGHTNING_BOLT]),
                P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            ]);
        let [stand] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LAST_STAND)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(bolt).targeting(stand).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(stand).to(GRAVEYARD).of(p1));
        assert!(game.player(p1).cards_in(LIBRARY).has(LIGHTNING_BOLT));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT));
        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
        Ok(())
    }

    #[test]
    fn test_last_stand_uses_last_known_power() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([TEST_LAST_STAND]).library([LIGHTNING_BOLT]),
                P2.active()
                    .hand([BATTLEGROWTH, DISFIGURE, LIGHTNING_BOLT])
                    .mana_pool(mana![G, B, R]),
            ]);
        let [stand] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LAST_STAND)?;
        let [growth] = game.player(p2).cards_in(HAND).exactly::<1>(BATTLEGROWTH)?;
        let [disfigure] = game.player(p2).cards_in(HAND).exactly::<1>(DISFIGURE)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(growth).targeting(stand).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        game.play([
            p2.cast(disfigure).targeting(stand).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(stand), Some(pt!(2, 2)));
        game.play([
            p2.cast(bolt).targeting(stand).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(stand).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);
        game.play([p1.end_turn(), p2.end_turn()])?;
        let context = events::AbilityContext {
            spell_or_ability: *stand,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    answers.characteristics(*stand, true).power_toughness,
                    Some(pt!(2, 2))
                );
                assert!(answers.eval(
                    &rules::counters(PLUS_ONE_PLUS_ONE).of(THIS).is(rules::Value(1).or_more()),
                    &context,
                    None,
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn last_known_counters_are_from_before_state_based_actions() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([GRIZZLY_BEARS]),
                P2.active()
                    .battlefield_tapped([HATEFLAYER])
                    .hand([BATTLEGROWTH])
                    .mana_pool(mana![2, R, G]),
            ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [hateflayer] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [growth] = game.player(p2).cards_in(HAND).exactly::<1>(BATTLEGROWTH)?;
        game.play([
            p2.cast(growth).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        game.play([
            p2.activate_ability(hateflayer.activated_ability()).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                bevy::log::trace!(
                    target: "verdigris::613.1",
                    live = ?answers.characteristics(*bears, false).power_toughness,
                    last_known = ?answers.characteristics(*bears, true).power_toughness,
                    live_toughness = answers.remaining_toughness(*bears, false),
                    last_known_toughness = answers.remaining_toughness(*bears, true),
                    "live versus last known characteristics"
                );
                assert!(answers.eval_for_trigger(
                    &rules::counters(PLUS_ONE_PLUS_ONE).of(THIS).is(rules::Value(1).or_more()),
                    &context,
                    None,
                ));
                assert!(answers.eval_for_trigger(
                    &rules::counters(MINUS_ONE_MINUS_ONE).of(THIS).is(rules::Value(5).or_more()),
                    &context,
                    None,
                ));
                assert!(
                    !answers.eval(
                        &rules::counters(PLUS_ONE_PLUS_ONE).of(THIS).is(rules::Value(1).or_more()),
                        &context,
                        None,
                    ),
                    "603.10: live evaluation must not read last-known counters; 704.5q removed one +1/+1 counter after the snapshot"
                );
                assert!(
                    answers.eval_for_trigger(&crate::creature().of(THIS), &context, None),
                    "603.10a: the dead permanent is a creature as it last existed"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn an_awakened_land_that_dies_was_a_creature_as_it_last_existed() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([COASTAL_DISCOVERY]).mana_pool(mana![5, U]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(discovery).accept()])?;
        game.tick();
        game.tick();
        game.play([
            TestPlayerActions::of(p1).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert!(game.has::<cards::Creature>(forest));
        game.play([
            p2.cast(murder).targeting(forest).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let context = events::AbilityContext {
            spell_or_ability: *forest,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers.eval_for_trigger(&crate::creature().of(THIS), &context, None),
                    "603.10a: the dead awakened land is a creature as it last existed"
                );
                assert!(
                    answers.eval_for_trigger(
                        &rules::subtype(vocabulary::prelude::ELEMENTAL).of(THIS),
                        &context,
                        None
                    ),
                    "603.10a: the dead awakened land was an Elemental as it last existed"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn modular_transfers_last_known_counters_to_an_artifact_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ARCBOUND_WORKER, ARCBOUND_WORKER]).mana_pool(mana![1, 1]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [worker, worker_target] =
            game.player(p1).cards_in(HAND).exactly::<2>(ARCBOUND_WORKER)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let plus_one_counters = |game: &MockGame, card| {
            game.get::<counters::Counters>(card).map_or(0, |held| held.get(PLUS_ONE_PLUS_ONE))
        };

        game.play([p1.cast(worker).pass_priority(), p2.pass_priority()])?;
        let [worker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCBOUND_WORKER)?;
        game.play([p1.cast(worker_target).pass_priority(), p2.pass_priority()])?;
        let [_, worker_target] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ARCBOUND_WORKER)?;
        assert_eq!(plus_one_counters(&game, worker), 1);
        assert_eq!(plus_one_counters(&game, worker_target), 1);

        game.play([
            p1.pass_priority(),
            p2.cast(bolt).targeting(worker).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(worker).to(GRAVEYARD).of(p1));
        assert!(game.target_choice().is_some());
        game.play([TestPlayerActions::of(p1).targeting(worker_target)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        assert_eq!(plus_one_counters(&game, worker_target), 2);
        Ok(())
    }

    #[test]
    fn ministrant_of_obligation_creates_two_spirit_tokens_when_it_dies() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([MINISTRANT_OF_OBLIGATION]),
                P2.active().hand([MURDER]).mana_pool(mana![B, B, B]),
            ]);
        let [ministrant] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MINISTRANT_OF_OBLIGATION)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(ministrant).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(ministrant).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).matching(SPIRIT_TOKEN).len(),
            2
        );
        let [spirit, _] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SPIRIT_TOKEN)?;
        assert!(game.has::<cards::Token>(spirit));
        Ok(())
    }

    #[test]
    fn recover_may_pay_to_return_the_card_from_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.graveyard([ICEFALL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![R, R]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "702.59a: the recover may is asked as the trigger resolves"
        );
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        game.tick();
        assert!(
            game.moved(icefall).to(HAND).of(p1),
            "702.59a: paid, return this card from your graveyard to your hand"
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn declining_recover_exiles_the_card() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.graveyard([ICEFALL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![R, R]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.decline()])?;
        game.tick();
        game.tick();
        assert!(
            game.moved(icefall).to(EXILE).of(p1),
            "702.59a: otherwise, exile this card"
        );
        assert_eq!(game.mana_pool(p1), mana![R, R]);
        Ok(())
    }

    #[test]
    fn recover_without_mana_is_exiled_without_a_question() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.graveyard([ICEFALL]).battlefield([GRIZZLY_BEARS]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.tick();
        game.tick();
        game.tick();
        assert!(
            game.pending_choice().is_none(),
            "118.12: nothing can pay, so no question is asked"
        );
        assert!(
            game.moved(icefall).to(EXILE).of(p1),
            "702.59a/118.12: the cost can't be paid, so exile this card"
        );
        Ok(())
    }

    #[test]
    fn an_opponents_creature_dying_does_not_trigger_your_recover() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([ICEFALL]).hand([MURDER]).mana_pool(mana![1, B, B, R, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [_icefall] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_none(),
            "702.59a: a creature put into an opponent's graveyard is not \"your graveyard\""
        );
        assert!(game.player(p1).cards_in(GRAVEYARD).has(ICEFALL));
        Ok(())
    }

    #[test]
    fn recover_does_not_trigger_while_the_card_is_in_hand() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.hand([ICEFALL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![R, R]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [_icefall] = game.player(p1).cards_in(HAND).exactly::<1>(ICEFALL)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            game.pending_choice().is_none(),
            "702.59a/113.6b: recover functions only while the card is in a graveyard"
        );
        assert!(game.player(p1).cards_in(HAND).has(ICEFALL));
        Ok(())
    }

    #[test]
    fn blind_hunter_drains_when_it_enters_and_when_the_creature_it_haunts_dies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BLIND_HUNTER])
                .mana_pool(mana![2, W, B])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2.hand([MURDER, MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B, 1, B, B]),
        ]);
        let [hunter_card] = game.player(p1).cards_in(HAND).exactly::<1>(BLIND_HUNTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [murder_hunter, murder_wolf, murder_bears] =
            game.player(p2).cards_in(HAND).exactly::<3>(MURDER)?;
        game.play([p1.cast(hunter_card).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 18, "702.55a: the enters drain");
        assert_eq!(game.life(p1), 22, "702.55a: the enters drain gains 2");
        let [hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder_hunter).targeting(hunter).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hunter).to(GRAVEYARD).of(p1));
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.player(p1).cards_in(EXILE).has(BLIND_HUNTER),
            "702.55a: haunt exiles the dying permanent"
        );
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(BLIND_HUNTER));
        assert_eq!(game.life(p2), 18, "702.55a: dying does not drain");
        assert_eq!(game.life(p1), 22, "702.55a: dying does not drain");
        game.play([
            p1.pass_priority(),
            p2.cast(murder_wolf).targeting(wolf).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(wolf).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.trigger_sources().len(),
            0,
            "702.55b: a creature it does not haunt dying"
        );
        assert_eq!(
            game.life(p2),
            18,
            "702.55b: a creature it does not haunt dying"
        );
        assert_eq!(
            game.life(p1),
            22,
            "702.55b: a creature it does not haunt dying"
        );
        if game.priority_player() == Some(p1.id) {
            game.pass_priority()?;
        }
        game.play([
            p2.cast(murder_bears).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([TestPlayerActions::of(p1).targeting(p1)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p2),
            18,
            "702.55c: target player may be its controller; P2 is not chosen"
        );
        assert_eq!(game.life(p1), 22, "702.55c: chosen P1 loses 2 and gains 2");
        assert!(game.player(p1).cards_in(EXILE).has(BLIND_HUNTER));
        Ok(())
    }

    #[test]
    fn blind_hunter_stays_in_the_graveyard_when_its_haunt_target_is_gone_on_resolution()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([BLIND_HUNTER, GRIZZLY_BEARS]),
                P2.active().hand([MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B]),
            ]);
        let [hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder_hunter, murder_bears] = game.player(p2).cards_in(HAND).exactly::<2>(MURDER)?;
        game.play([
            p2.cast(murder_hunter).targeting(hunter).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hunter).to(GRAVEYARD).of(p1));
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([
            p2.cast(murder_bears).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(BLIND_HUNTER),
            "608.2b: an illegal haunt target leaves the card in the graveyard"
        );
        assert!(game.player(p1).cards_in(EXILE).has_no(BLIND_HUNTER));
        assert_eq!(game.life(p2), 20);
        assert_eq!(game.life(p1), 20);
        Ok(())
    }

    #[test]
    fn the_haunted_creature_leaving_without_dying_does_not_trigger_haunt() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([BLIND_HUNTER, GRIZZLY_BEARS]),
                P2.active().hand([MURDER, UNSUMMON]).mana_pool(mana![1, B, B, U]),
            ]);
        let [hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        game.play([
            p2.cast(murder).targeting(hunter).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hunter).to(GRAVEYARD).of(p1));
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.player(p1).cards_in(EXILE).has(BLIND_HUNTER));
        game.play([
            p2.cast(unsummon).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(
            game.trigger_sources().len(),
            0,
            "702.55b: leaving without dying is not the haunted creature dying"
        );
        assert_eq!(game.life(p2), 20);
        assert_eq!(game.life(p1), 20);
        assert!(game.player(p1).cards_in(EXILE).has(BLIND_HUNTER));
        Ok(())
    }

    #[test]
    fn a_stolen_blind_hunter_haunts_for_its_thief_and_its_owner_controls_the_exile_trigger()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ACT_OF_TREASON]).mana_pool(mana![2, R]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([BLIND_HUNTER])
                .hand([MURDER, MURDER])
                .mana_pool(mana![1, B, B, 1, B, B]),
        ]);
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [hunter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
        let [murder_hunter, murder_bears] = game.player(p2).cards_in(HAND).exactly::<2>(MURDER)?;
        game.play([
            p1.cast(treason).targeting(hunter).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        game.play([
            p1.pass_priority(),
            p2.cast(murder_hunter).targeting(hunter).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hunter).to(GRAVEYARD).of(p2));
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        let [hunter_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(BLIND_HUNTER)?;
        let [murder_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(MURDER)?;
        game.play([p2.arrange_graveyard([hunter_buried, murder_buried])])?;
        for _ in 0..20 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.player(p2).cards_in(EXILE).has(BLIND_HUNTER),
            "702.55a: the stolen Hunter is exiled haunting the thief's chosen creature"
        );
        if game.priority_player() == Some(p1.id) {
            game.pass_priority()?;
        }
        game.play([
            p2.cast(murder_bears).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        game.play([TestPlayerActions::of(p2).targeting(p1)])?;
        for _ in 0..20 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority()?;
        }
        assert_eq!(
            game.life(p1),
            18,
            "108.4a: in exile the owner controls the trigger"
        );
        assert_eq!(
            game.life(p2),
            22,
            "108.4a: in exile the owner controls the trigger"
        );
        Ok(())
    }

    #[test]
    fn a_token_blind_hunter_dies_without_haunting() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BLIND_HUNTER]).hand([REPLICATION_TECHNIQUE]).mana_pool(mana![4, U]),
            P2.battlefield([GRIZZLY_BEARS, FOREST]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [real_hunter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLIND_HUNTER)?;
        let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast(technique).targeting(real_hunter).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.play([
            p1.accept(),
            TestPlayerActions::of(p1).targeting(real_hunter),
            p2.accept(),
            TestPlayerActions::of(p2).targeting(forest),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let hunters = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BLIND_HUNTER)?;
        let token_hunter = hunters
            .iter()
            .find(|hunter| game.has::<cards::Token>(**hunter))
            .copied()
            .expect("the token Hunter");
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(token_hunter).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(
            !game.card(token_hunter).is_in(BATTLEFIELD).of(p1),
            "704.5d: the token ceases to exist"
        );
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        for _ in 0..20 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.player(p1).cards_in(EXILE).has_no(BLIND_HUNTER),
            "702.55a: a token cannot be exiled haunting a creature"
        );
        assert!(game.card(real_hunter).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        Ok(())
    }

    #[test]
    fn a_stolen_creature_dying_triggers_only_its_owners_recover() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ACT_OF_TREASON, MURDER])
                .mana_pool(mana![3, R, B, B, R, R])
                .graveyard([ICEFALL]),
            P2.battlefield([GRIZZLY_BEARS]).graveyard([ICEFALL]).mana_pool(mana![R, R]),
        ]);
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [icefall_p1] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
        let [icefall_p2] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(ICEFALL)?;
        game.play([
            p1.cast(treason).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.moved(bears).to(GRAVEYARD).of(p2),
            "400.3: a creature you control but don't own goes to its owner's graveyard"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            matches!(
                game.pending_choice(),
                Some(crate::actions::Choice::Pick(pick)) if pick.player == p2.id
            ),
            "702.59a: only the owner's recover is asked (\"your graveyard\", 400.3)"
        );
        game.play([p2.accept()])?;
        game.tick();
        game.tick();
        game.tick();
        assert!(
            game.moved(icefall_p2).to(HAND).of(p2),
            "702.59a: the owner pays {{R}}{{R}} and returns their Icefall"
        );
        assert!(
            game.card(icefall_p1).is_in(GRAVEYARD).of(p1),
            "702.59a: the thief's recover never triggered"
        );
        assert_eq!(
            game.mana_pool(p2),
            mana![],
            "the owner paid the recover cost"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![R, R],
            "only Act of Treason and Murder were paid"
        );
        assert!(game.pending_choice().is_none());
        Ok(())
    }
}
