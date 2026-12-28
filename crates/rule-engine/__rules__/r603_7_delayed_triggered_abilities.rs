use bevy::prelude::{Commands, Entity, MessageReader, Query, Res, ResMut};

use crate::abilities;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use vocabulary::card_text::effects::RESULT_OBJECTS;
use vocabulary::logic;

/// 603.7. An effect may create a delayed triggered ability that can do something at a later time.
/// A delayed triggered ability will contain “when,” “whenever,” or “at,” although that word won’t
/// usually begin the ability.
///
/// # See also
///
/// 603.7b A delayed triggered ability will trigger only once—the next time its trigger event
/// occurs—unless it has a stated duration, such as “this turn.” If its trigger event occurs more
/// than once simultaneously and the ability doesn’t have a stated duration, the controller of the
/// delayed triggered ability chooses which event causes the ability to trigger.
///
/// 603.7c A delayed triggered ability that refers to a particular object still affects it even if
/// the object changes characteristics. However, if that object is no longer in the zone it’s
/// expected to be in at the time the delayed triggered ability resolves, the ability won’t affect
/// it. (Note that if that object left that zone and then returned, it’s a new object and thus won’t
/// be affected. See rule 400.7.)
///
/// 603.7e If an activated or triggered ability creates a delayed triggered ability, the source of
/// that delayed triggered ability is the same as the source of that other ability. The controller
/// of that delayed triggered ability is the player who controlled that other ability as it
/// resolved.
///
/// # Notes
///
/// 508.4. If a creature is put onto the battlefield attacking, its controller chooses which
/// defending player, planeswalker a defending player controls, or battle a defending player
/// protects it’s attacking as it enters the battlefield (unless the effect that put it onto the
/// battlefield specifies what it’s attacking). Similarly, if an effect states that a creature is
/// attacking, its controller chooses which defending player, planeswalker a defending player
/// controls, or battle a defending player protects it’s attacking (unless the effect has already
/// specified). Such creatures are “attacking” but, for the purposes of trigger events and effects,
/// they never “attacked.”
///
/// 802.3. As the attacking player declares each attacking creature, they choose a defending player,
/// a planeswalker controlled by a defending player, or a battle protected by a defending player for
/// it to attack. See rule 508, “Declare Attackers Step.”
///
/// Mobilize's tokens attack the player named by the `Attack` event, which is the defending player
/// (506.2, 508.4). With several defending players (802.2) the controller's choice is not modelled,
/// and neither is attacking a planeswalker or battle.
///
/// A `BeginningOfNext` delayed triggered ability fires at the next beginning of its step for the
/// players it names: `the_next(STEP)` any player's, `the_next(STEP).of(YOU)` the controller's
/// (rebound, 702.88a “your next upkeep”). `beginning_of_next_cleanup` (Waylay's knight tokens)
/// names every player, as its text does.
///
/// A `BeginningOfStep` delayed triggered ability is not consumed when it queues: epic
/// (702.50a, “at the beginning of each of your upkeeps for the rest of the game”) has a
/// stated duration, so it triggers at every matching step beginning (603.7b).
///
/// Known bug: a dashed permanent that left the battlefield and returned is still
/// affected at the next end step, against 603.7c: "if that object left that zone
/// and then returned, it's a new object and thus won't be affected." The move
/// performer follows the `LeftZone` chain to the newest object, so a zone check
/// on the ability's object passes for the returned object; fix: check `from` on
/// the object the ability names before following the zone chain
/// (`mtds/effect_performer/move_to_zone.rs`).
///
/// A reflexive delayed triggered ability (`TriggerEvent::Immediately`, built by
/// `when_you_do`) is checked immediately after being created (603.12): this system
/// queues it on the stack the next time it runs, whatever step is current, and the
/// objects it was created with (the acting effect’s `created`, 702.154a’s tapped
/// creature) travel with it as its `RESULT_OBJECTS`.
pub fn r603_7_delayed_triggered_abilities(
    mut steps: MessageReader<turns::StepStarted>,
    mut commands: Commands,
    mut queue: ResMut<stack::TriggerQueue>,
    delayed: Query<(Entity, &stack::DelayedTrigger)>,
    state: Res<turns::TurnState>,
    players: players::Players,
    answers: rules::Rules,
) {
    let state = state.into_inner();
    let started: Vec<turns::Step> = steps.read().map(|step| **step).collect();
    if !started.is_empty() || !delayed.is_empty() {
        bevy::log::trace!(target: "verdigris::603.7", started = ?started, delayed_count = delayed.iter().count(), current_step = ?state.turn.step, active = ?state.turn.active, "delayed trigger system run");
    }
    let immediate: Vec<(Entity, stack::DelayedTrigger)> = delayed
        .iter()
        .filter_map(|(entity, trigger)| match trigger.ability.event {
            abilities::TriggerEvent::Immediately => Some((entity, trigger.clone())),
            abilities::TriggerEvent::BeginningOfStep(_, _)
            | abilities::TriggerEvent::BeginningOfNext(_, _)
            | abilities::TriggerEvent::Provided { .. } => None,
        })
        .collect();
    for (entity, trigger) in immediate {
        bevy::log::trace!(target: "verdigris::603.12", entity = ?entity, source = ?trigger.source, controller = ?trigger.controller, objects = ?trigger.objects, effect = ?trigger.ability.effect.kind, "reflexive delayed trigger checked immediately after creation, queueing on stack");
        commands.entity(entity).despawn();
        let event_args = stack::TriggerEventArgs {
            args: vec![(
                RESULT_OBJECTS,
                logic::ArgValue::Entities(trigger.objects.clone()),
            )],
            ..stack::TriggerEventArgs::EMPTY
        };
        queue.push_checked_with_controller(
            trigger.source,
            Some(trigger.controller),
            trigger.ability,
            &answers,
            event_args,
        );
    }
    for step in &started {
        for (entity, trigger) in delayed.iter() {
            bevy::log::trace!(target: "verdigris::603.7", entity = ?entity, source = ?trigger.source, controller = ?trigger.controller, objects = ?trigger.objects, step = ?*step, active = ?state.turn.active, event = ?trigger.ability.event, effect = ?trigger.ability.effect.kind, "delayed trigger considered at step");
        }
        let ready: Vec<(Entity, stack::DelayedTrigger, bool)> = delayed
            .iter()
            .filter_map(|(entity, trigger)| {
                let consumed = match &trigger.ability.event {
                    abilities::TriggerEvent::BeginningOfNext(expected, who) => (*step == *expected
                        && {
                            let in_turn_order = players.in_turn_order();
                            who.resolve(Some(trigger.controller), &in_turn_order)
                                .contains(&state.turn.active)
                        })
                    .then_some(true),
                    abilities::TriggerEvent::BeginningOfStep(expected, _) => (*step == *expected
                        && state.turn.active == trigger.controller)
                        .then_some(false),
                    abilities::TriggerEvent::Provided { .. }
                    | abilities::TriggerEvent::Immediately => None,
                }?;
                Some((entity, trigger.clone(), consumed))
            })
            .collect();
        for (entity, trigger, consumed) in ready {
            bevy::log::trace!(target: "verdigris::603.7", entity = ?entity, source = ?trigger.source, controller = ?trigger.controller, objects = ?trigger.objects, consumed, "delayed trigger ready, queueing on stack");
            if consumed {
                commands.entity(entity).despawn();
            }
            let event_args = stack::TriggerEventArgs {
                args: vec![(
                    RESULT_OBJECTS,
                    logic::ArgValue::Entities(trigger.objects.clone()),
                )],
                ..stack::TriggerEventArgs::EMPTY
            };
            queue.push_checked_with_controller(
                trigger.source,
                Some(trigger.controller),
                trigger.ability,
                &answers,
                event_args,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::events;
    use crate::mana;
    use crate::prelude::*;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;
    use crate::zones;
    use vocabulary::card_text::put;
    use vocabulary::{HUMAN, OX, RED, SOLDIER, WARRIOR};

    #[test]
    fn a_decayed_attacker_is_sacrificed_when_the_end_of_combat_step_begins() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([DECAYED_ZOMBIE_TOKEN]), P2]);
        let [zombie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([zombie]),
        ])?;
        assert!(game.trigger_sources().contains(&zombie.into()));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert!(game.card(zombie).is_in(BATTLEFIELD).of(p1));
        let before = game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count());
        assert_eq!(before, 1);

        game.play([
            p1.pass_to(turns::Step::EndOfCombat),
            p2.pass_to(turns::Step::EndOfCombat),
        ])?;
        assert!(game.card(zombie).is_in(BATTLEFIELD).of(p1));

        game.pass_priority()?;
        assert!(game.trigger_sources().contains(&zombie.into()));
        game.play([p2.pass_priority(), p1.pass_priority()])?;

        let rows = game.did_rows::<events::Sacrifice>();
        assert!(
            rows.iter().any(|row| row.arg == *events::Sacrifice::PERMANENT
                && row.value == frogmyr::Value::Entity((*zombie).to_bits())),
            "the decayed attacker was sacrificed when the end of combat step began"
        );
        assert!(
            !game.card(zombie).is_in(BATTLEFIELD).of(p1)
                && !game.card(zombie).is_in(GRAVEYARD).of(p1)
                && !game.card(zombie).is_in(HAND).of(p1)
                && !game.card(zombie).is_in(EXILE).of(p1)
                && !game.has::<zones::InZone>(zombie),
            "704.5d: a sacrificed token ceases to exist, so it is in no zone"
        );
        let rows = game.did_rows::<events::Sacrifice>();
        let sequences: std::collections::BTreeSet<u32> = rows.iter().map(|row| row.seq).collect();
        assert_eq!(sequences.len(), 1);
        let sacrifices: Vec<_> =
            rows.iter().filter(|row| row.arg == *events::Sacrifice::PERMANENT).collect();
        assert_eq!(sacrifices.len(), 1);
        assert_eq!(
            sacrifices[0].value,
            frogmyr::Value::Entity((*zombie).to_bits())
        );
        let after = game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count());
        assert_eq!(after, 0);
        Ok(())
    }

    #[test]
    fn myriad_creates_a_tapped_and_attacking_copy_for_each_other_opponent_exiled_at_end_of_combat()
    -> TestResult {
        const WYRMS_CROSSING_PATROL: Card = Card {
            name: TestCardName("Wyrm's Crossing Patrol"),
            definition: || {
                cards::creature("Wyrm's Crossing Patrol", cost![W], pt!(1, 1))
                    .subtype(HUMAN)
                    .subtype(SOLDIER)
                    .keyword(myriad())
            },
        };
        let (mut game, [p1, p2, p3]) =
            MockGame::new([P1.battlefield([WYRMS_CROSSING_PATROL]), P2, P3]);
        let [patrol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WYRMS_CROSSING_PATROL)?;
        game.play([
            p1.pass_to(turns::Step::BeginningOfCombat),
            p2.pass_to(turns::Step::BeginningOfCombat),
            p3.pass_to(turns::Step::BeginningOfCombat),
        ])?;
        game.play([p1.choose_defending_player(p2)])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p3.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([patrol]),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
            p1.accept(),
            p1.pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(WYRMS_CROSSING_PATROL)?;
        let token = copies
            .iter()
            .find(|copy| game.has::<cards::Token>(**copy))
            .copied()
            .expect("one of the copies is the myriad token");
        assert!(game.is_tapped(token), "702.116a: the token is tapped");
        assert!(game.is_attacking(token), "702.116a: the token is attacking");
        assert_eq!(
            game.get::<cards::Attacking>(token).map(|attacking| *attacking),
            Some(p3.id),
            "702.116a: the token attacks the opponent other than the defending player"
        );
        assert_eq!(
            game.get::<cards::Attacking>(patrol).map(|attacking| *attacking),
            Some(p2.id),
            "the declared attacker attacks the defending player"
        );
        game.play([
            p1.pass_to(turns::Step::EndOfCombat),
            p2.pass_to(turns::Step::EndOfCombat),
            p3.pass_to(turns::Step::EndOfCombat),
        ])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        let surviving =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WYRMS_CROSSING_PATROL)?;
        assert_eq!(
            surviving[0], patrol,
            "702.116a: the token is exiled at end of combat"
        );
        Ok(())
    }

    const DALKOVAN_PACKBEASTS: Card = Card {
        name: TestCardName("Dalkovan Packbeasts"),
        definition: || {
            card! {
                cards::creature("Dalkovan Packbeasts", cost![2, W], pt!(0, 4))
                    .subtype(OX)
                    .keyword(vigilance())
                    .keyword(mobilize(3));
            }
        },
    };
    const WARRIOR_TOKEN: Card = Card {
        name: TestCardName("Warrior Token"),
        definition: || {
            vocabulary::card_text::cards::token([RED]).creature(pt!(1, 1)).subtype(WARRIOR)
        },
    };

    #[test]
    fn mobilize_creates_tapped_attacking_tokens_sacrificed_at_the_next_end_step() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([DALKOVAN_PACKBEASTS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
                .hand([REPLICATION_TECHNIQUE]),
            P2,
        ]);
        let [packbeasts] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DALKOVAN_PACKBEASTS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([packbeasts]),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [warrior_1, warrior_2, warrior_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(WARRIOR_TOKEN)?;
        for token in [warrior_1, warrior_2, warrior_3] {
            assert!(game.is_tapped(token));
            assert!(game.is_attacking(token));
        }
        assert_eq!(
            game.get::<cards::Attacking>(warrior_1).map(|attacking| *attacking),
            Some(p2.id),
            "508.4: the tokens attack the defending player"
        );
        let attacks = game
            .did_rows::<events::Attack>()
            .into_iter()
            .filter(|row| row.arg == *events::Attack::ATTACKER)
            .count();
        assert_eq!(attacks, 1);
        let delayed = game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count());
        assert_eq!(delayed, 1);

        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);

        game.play([
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
        let [island_1, island_2, island_3, island_4, island_5] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<5>(ISLAND)?;
        game.play([p1
            .activate_ability(island_1.ability())
            .activate_ability(island_2.ability())
            .activate_ability(island_3.ability())
            .activate_ability(island_4.ability())
            .activate_ability(island_5.ability())
            .cast(technique)
            .targeting(warrior_1)
            .pass_priority()])?;
        game.play([p2.pass_priority(), p1.decline()])?;
        while game.stack().count() > 0 {
            game.pass_priority_all()?;
        }
        let warriors = game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(WARRIOR_TOKEN)?;
        let copy = warriors
            .iter()
            .find(|warrior| {
                ![warrior_1, warrior_2, warrior_3].iter().any(|original| **original == **warrior)
            })
            .copied()
            .expect("Replication Technique made one copy of a Warrior token");
        assert!(
            !game.is_tapped(copy),
            "707.2: the copy does not copy the status of the token, and its creation says nothing about tapping"
        );

        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(WARRIOR_TOKEN));
        game.pass_priority()?;
        assert!(game.trigger_sources().contains(&packbeasts.into()));
        game.play([p2.pass_priority(), p1.pass_priority()])?;

        let surviving = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WARRIOR_TOKEN)?;
        assert_eq!(surviving[0], copy, "only the copy survives the end step");
        let sacrifices: Vec<_> = game
            .did_rows::<events::Sacrifice>()
            .into_iter()
            .filter(|row| row.arg == *events::Sacrifice::PERMANENT)
            .collect();
        assert_eq!(sacrifices.len(), 3);
        for token in [warrior_1, warrior_2, warrior_3] {
            assert!(
                sacrifices
                    .iter()
                    .any(|row| row.value == frogmyr::Value::Entity((*token).to_bits()))
            );
        }
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            0
        );
        Ok(())
    }

    #[test]
    fn a_dashed_creature_attacks_at_once_and_returns_to_hand_at_the_next_end_step() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([KOLAGHAN_SKIRMISHER]).mana_pool(mana![2, B]), P2]);
        let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        game.play([p1.cast(skirmisher).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(game.last_rejection(), None, "accepting dash");
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [skirmisher] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        assert_eq!(
            game.stack().count(),
            0,
            "702.109a: no ability is on the stack as the dashed permanent enters; the delayed trigger is already created"
        );
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.109a: the delayed return trigger was created as the spell resolved"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([skirmisher]),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 18);

        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        game.pass_priority()?;
        assert!(game.trigger_sources().contains(&skirmisher.into()));
        game.pass_priority()?;
        game.pass_priority()?;
        game.pass_priority()?;
        game.pass_priority()?;
        assert!(game.moved(skirmisher).to(HAND).of(p1));
        game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        Ok(())
    }

    #[test]
    fn a_dashed_creature_enters_tapped_without_a_replacement_choice_against_imposing_sovereign()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KOLAGHAN_SKIRMISHER]).mana_pool(mana![2, B]),
            P2.battlefield([IMPOSING_SOVEREIGN]),
        ]);
        let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        game.play([p1.cast(skirmisher).accept()])?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.pending_choice(),
            None,
            "702.109a: dash creates its delayed trigger without changing how the permanent enters, so 616.1 asks nothing about ordering it against Imposing Sovereign"
        );
        let [skirmisher] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        assert!(
            game.is_tapped(skirmisher),
            "Imposing Sovereign: creatures your opponents control enter tapped"
        );
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.109a: the delayed return trigger was still created"
        );
        Ok(())
    }

    const BLINKER: Card = Card {
        name: TestCardName("Test Blinker"),
        definition: || {
            {
                cards::instant("Test Blinker", cost![W]).spell(
                    exile(vocabulary::card_text::target(
                        1,
                        vocabulary::card_text::creature(),
                    ))
                    .then(|gone| {
                        put(gone).into(BATTLEFIELD.under(vocabulary::terms::arg_ref::OWNER)).into()
                    }),
                )
            }
        },
    };

    #[test]
    #[ignore = "known bug: a dashed creature exiled and returned is still put into its owner's hand at the end step; expected: 603.7c 'if that object left that zone and then returned, it's a new object and thus won't be affected'; fix: check `from` on the object the ability names before following the zone chain (mtds/effect_performer/move_to_zone.rs)"]
    fn a_dashed_creature_exiled_and_returned_stays_on_the_battlefield_at_the_next_end_step()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KOLAGHAN_SKIRMISHER, BLINKER]).mana_pool(mana![2, B, W]),
            P2,
        ]);
        let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        let [blinker] = game.player(p1).cards_in(HAND).exactly::<1>(BLINKER)?;
        game.play([p1.cast(skirmisher).accept()])?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        while game.stack().count() > 0 {
            game.pass_priority()?;
        }
        game.tick();
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.109a: the delayed return trigger was created as the dashed permanent entered"
        );
        let [skirmisher] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        game.play([
            p1.cast(blinker).targeting(skirmisher).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        assert_ne!(
            returned, skirmisher,
            "400.7: the returned card is a new object"
        );
        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        for _ in 0..4 {
            game.pass_priority()?;
        }
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(KOLAGHAN_SKIRMISHER),
            "603.7c: if that object left that zone and then returned, it's a new object and thus won't be affected"
        );
        Ok(())
    }

    #[test]
    fn a_creature_dashed_on_an_opponents_turn_returns_to_hand_at_that_turns_end_step() -> TestResult
    {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([LEYLINE_OF_ANTICIPATION])
                    .hand([KOLAGHAN_SKIRMISHER])
                    .mana_pool(mana![2, B]),
                P2.active(),
            ]);
        let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        game.play([p2.pass_priority()])?;
        game.play([p1.cast(skirmisher).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting dash on the opponent's turn"
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [skirmisher] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;

        game.play([p2.pass_to(turns::Step::End), p1.pass_to(turns::Step::End)])?;
        game.pass_priority()?;
        assert!(
            game.trigger_sources().contains(&skirmisher.into()),
            "603.7b: the next end step is the end step of the opponent's turn, where it began"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert!(game.moved(skirmisher).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn waylay_on_the_opponents_turn_is_gone_after_that_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([WAYLAY]).mana_pool(mana![2, W]), P2.active()]);
        let [waylay] = game.player(p1).cards_in(HAND).exactly::<1>(WAYLAY)?;
        game.play([
            p2.pass_priority(),
            p1.cast(waylay).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 3);
        for _ in 0..60 {
            if game.turn().active == p1.id {
                break;
            }
            if let Some(actions::Choice::Pick(pick)) = game.pending_choice() {
                let all: Vec<_> = pick.fixed().unwrap().iter().copied().collect();
                game.play([p1.order_triggers([all[0], all[1], all[2]])])?;
            }
            game.pass_priority_all()?;
        }
        assert_eq!(game.turn().active, p1.id);
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            0,
            "603.7b: the next cleanup step was the opponent's"
        );
        Ok(())
    }

    #[test]
    fn a_creature_cast_for_its_mana_cost_rather_than_dash_stays_on_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([KOLAGHAN_SKIRMISHER]).mana_pool(mana![1, B]), P2]);
        let [skirmisher] = game.player(p1).cards_in(HAND).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        game.play([p1.cast(skirmisher).decline()])?;
        game.tick();
        game.tick();
        assert_eq!(game.last_rejection(), None, "declining dash");
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        game.play([
            p1.pass_to(turns::Step::End),
            p2.pass_to(turns::Step::End),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOLAGHAN_SKIRMISHER)?;
        Ok(())
    }

    #[test]
    fn a_warped_creature_is_exiled_at_the_next_end_step_and_may_be_cast_again_from_exile()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BYGONE_COLOSSUS])
                .battlefield([
                    MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                    MOUNTAIN,
                ])
                .mana_pool(mana![3]),
            P2,
        ]);
        let [colossus] = game.player(p1).cards_in(HAND).exactly::<1>(BYGONE_COLOSSUS)?;
        game.play([p1.cast(colossus).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting warp: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![], "the {{3}} warp cost");
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [colossus] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BYGONE_COLOSSUS)?;
        assert_eq!(
            game.stack().count(),
            0,
            "702.185a: no ability is on the stack as the warped permanent enters; the delayed trigger is already created"
        );
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.185a: the delayed exile trigger was created as the spell resolved"
        );
        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.pass_priority()?;
        assert!(game.trigger_sources().contains(&colossus.into()));
        game.pass_priority()?;
        game.pass_priority()?;
        game.pass_priority()?;
        game.pass_priority()?;
        assert!(game.moved(colossus).to(EXILE).of(p1));
        let [exiled_early] = game.player(p1).cards_in(EXILE).exactly::<1>(BYGONE_COLOSSUS)?;
        let err = game.play([p1.cast(exiled_early)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: exiled_early.into()
            }),
            "702.185a: not castable until the current turn has ended"
        );

        for _ in 0..40 {
            let turn = *game.turn();
            if turn.number == 3 && turn.active == p1.id && turn.step == turns::Step::PrecombatMain {
                break;
            }
            game.pass_priority_all()?;
        }
        let mountains = game.player(p1).cards_in(BATTLEFIELD).exactly::<9>(MOUNTAIN)?;
        for mountain in mountains {
            game.play([p1.activate_ability(mountain.ability())])?;
        }
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(BYGONE_COLOSSUS)?;
        game.play([p1.cast(exiled).pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "the {{9}} mana cost from exile"
        );
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BYGONE_COLOSSUS)?;
        game.play([
            p1.pass_to(turns::Step::End),
            p2.pass_to(turns::Step::End),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BYGONE_COLOSSUS)?;
        Ok(())
    }

    #[test]
    fn a_warp_card_in_exile_that_was_not_warped_cannot_be_cast_from_exile() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.exile([BYGONE_COLOSSUS]).mana_pool(mana![9]), P2]);
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(BYGONE_COLOSSUS)?;
        let err = game.play([p1.cast(exiled)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: exiled.into()
            })
        );
        assert!(game.card(exiled).is_in(EXILE).of(p1));
        assert_eq!(game.mana_pool(p1), mana![9]);
        Ok(())
    }

    #[test]
    fn a_blitzed_creature_is_sacrificed_at_the_next_end_step_and_its_owner_draws_a_card()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GIRDER_GOONS]).mana_pool(mana![3, B]), P2]);
        let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GIRDER_GOONS)?;
        game.play([p1.cast(goons).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(game.last_rejection(), None, "accepting blitz");
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [goons] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
        assert_eq!(
            game.stack().count(),
            0,
            "702.152a: no ability is on the stack as the blitzed permanent enters; the delayed trigger is already created"
        );
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.152a: the delayed sacrifice trigger was created as the spell resolved"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([goons]),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 16);

        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
        game.pass_priority()?;
        assert!(game.trigger_sources().contains(&goons.into()));
        game.pass_priority()?;
        game.pass_priority()?;
        assert!(game.moved(goons).to(GRAVEYARD).of(p1));
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order their triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<_> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2);
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        game.pass_priority()?;
        game.pass_priority()?;
        game.pass_priority()?;
        game.pass_priority()?;
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [rogue] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_TOKEN)?;
        assert!(game.is_tapped(rogue));
        Ok(())
    }

    #[test]
    fn a_creature_cast_for_its_mana_cost_rather_than_blitz_stays_on_the_battlefield() -> TestResult
    {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GIRDER_GOONS]).mana_pool(mana![4, B]), P2]);
        let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GIRDER_GOONS)?;
        game.play([p1.cast(goons).decline()])?;
        game.tick();
        game.tick();
        assert_eq!(game.last_rejection(), None, "declining blitz");
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            0,
            "702.152a: no delayed sacrifice trigger is created when the blitz cost was not paid"
        );
        game.play([
            p1.pass_to(turns::Step::End),
            p2.pass_to(turns::Step::End),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GIRDER_GOONS)?;
        assert!(game.player(p1).cards_in(HAND).is_empty());
        Ok(())
    }

    #[test]
    fn multiple_instances_of_blitz_each_refer_to_their_own_payment() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GARY_GOONS]).mana_pool(mana![1, B]), P2]);
        let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_GOONS)?;
        game.play([p1.cast(goons).decline()])?;
        game.play([p1.accept()])?;
        assert_eq!(game.last_rejection(), None, "702.152b: second blitz paid");
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [goons] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_GOONS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([goons]),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 16, "702.152a: blitzed this turn has haste");
        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_GOONS)?;
        game.pass_priority()?;
        assert!(game.trigger_sources().contains(&goons.into()));
        game.pass_priority()?;
        game.pass_priority()?;
        assert!(game.moved(goons).to(GRAVEYARD).of(p1));
        for _ in 0..4 {
            game.pass_priority()?;
        }
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_the_second_blitz_by_its_announced_form_pays_only_that_blitz() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GARY_GOONS]).mana_pool(mana![1, B]), P2]);
        let [goons] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_GOONS)?;
        game.play([p1.cast_in_form(
            goons,
            vocabulary::terms::CastForm::Alternative(
                vocabulary::terms::KeywordId("702.152a/blitz"),
                1,
            ),
        )])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.152b: second blitz is payable"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_GOONS)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }
}
