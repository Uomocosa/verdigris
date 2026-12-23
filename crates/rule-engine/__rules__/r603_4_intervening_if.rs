use bevy::prelude::{Entity, MessageReader, Query, Res, ResMut, With};

use crate::EXILE;
use crate::abilities;
use crate::cards;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use crate::zones;

/// 603.4. A triggered ability may read “When/Whenever/At [trigger event], if [condition],
/// [effect].” When the trigger event occurs, the ability checks whether the stated condition is
/// true. The ability triggers only if it is; otherwise it does nothing. If the ability triggers,
/// it checks the stated condition again as it resolves. If the condition isn’t true at that time,
/// the ability is removed from the stack and does nothing. Note that this mirrors the check for
/// legal targets. This rule is referred to as the “intervening ‘if’ clause” rule. (The word “if”
/// has only its normal English meaning anywhere else in the text of a card; this rule only
/// applies to an “if” that immediately follows a trigger condition.)
///
/// # See also
///
/// Example: Felidar Sovereign reads, “At the beginning of your upkeep, if you have 40 or more
/// life, you win the game.” Its controller’s life total is checked as that player’s upkeep
/// begins. If that player has 39 or less life, the ability doesn’t trigger at all. If that
/// player has 40 or more life, the ability triggers and goes on the stack. As the ability
/// resolves, that player’s life total is checked again. If that player has 39 or less life at
/// this time, the ability is removed from the stack and has no effect. If that player has 40 or
/// more life at this time, the ability resolves and that player wins the game.
///
/// # Notes
///
/// 702.62a’s upkeep ability functions in exile, where a suspended card has no battlefield
/// marker and no controller; the exile branch reads exiled cards’ beginning-of-step abilities
/// with the owner as controller (603.3a).
pub fn r603_4_intervening_if(
    mut steps: MessageReader<turns::StepStarted>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<
        (Entity, &cards::Controller, &cards::TriggeredAtStep),
        With<cards::OnBattlefield>,
    >,
    exiled: Query<(Entity, &cards::Owner, &zones::InZone), With<cards::CardDefinition>>,
    lives: Query<(Entity, &players::Life)>,
    state: Res<turns::TurnState>,
    answers: rules::Rules,
) {
    let state = state.into_inner();
    for step in steps.read() {
        for (source, controller, at_steps) in sources.iter() {
            let controller = **controller;
            for at_step in at_steps.iter() {
                let triggered = match at_step.event {
                    abilities::TriggerEvent::BeginningOfStep(expected, who) => {
                        **step == expected && {
                            let players: Vec<players::PlayerId> =
                                lives.iter().map(|(player, _)| players::PlayerId(player)).collect();
                            who.resolve(Some(controller), &players).contains(&state.turn.active)
                        }
                    }
                    abilities::TriggerEvent::BeginningOfNext(expected) => {
                        **step == expected && state.turn.active == controller
                    }
                    abilities::TriggerEvent::Provided { .. } => false,
                };
                bevy::log::trace!(
                    target: "verdigris::603.2",
                    source = ?source,
                    step = ?**step,
                    triggered,
                    "step trigger check"
                );
                if !triggered {
                    continue;
                }
                queue.push_checked(
                    source,
                    at_step.clone(),
                    &answers,
                    stack::TriggerEventArgs::EMPTY,
                );
            }
        }
        let player_ids: Vec<players::PlayerId> =
            lives.iter().map(|(player, _)| players::PlayerId(player)).collect();
        for (source, owner, in_zone) in exiled.iter() {
            if !answers.zones.contains(EXILE, **in_zone) {
                continue;
            }
            for ability in answers.characteristics(source, true).triggered_abilities {
                let abilities::TriggerEvent::BeginningOfStep(expected, who) = ability.event else {
                    continue;
                };
                let triggered = **step == expected
                    && who.resolve(Some(**owner), &player_ids).contains(&state.turn.active)
                    && answers.triggered_ability_functions_in_zone(&ability, source);
                bevy::log::trace!(
                    target: "verdigris::603.2",
                    source = ?source,
                    owner = ?**owner,
                    step = ?**step,
                    triggered,
                    "exile step trigger check"
                );
                if triggered {
                    queue.push_checked_with_controller(
                        source,
                        Some(**owner),
                        ability,
                        &answers,
                        stack::TriggerEventArgs::EMPTY,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use bevy::prelude::Entity;

    #[test]
    fn felidar_sovereign_wins_at_forty_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::Untap)
            .players([P1.battlefield([FELIDAR_SOVEREIGN]).life(40), P2]);
        let [sovereign] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FELIDAR_SOVEREIGN)?;
        assert!(game.card(sovereign).is_in(BATTLEFIELD).of(p1));
        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.has_won(p1));
        Ok(())
    }

    #[test]
    fn felidar_sovereign_does_not_trigger_below_forty_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::Untap)
            .players([P1.battlefield([FELIDAR_SOVEREIGN]).life(39), P2]);
        let [sovereign] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FELIDAR_SOVEREIGN)?;
        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.card(sovereign).is_in(BATTLEFIELD).of(p1));
        assert!(!game.has_won(p1));
        assert_eq!(game.life(p1), 39);
        assert_eq!(game.trigger_sources().len(), 0);
        Ok(())
    }

    #[test]
    fn vanishing_removes_a_time_counter_each_upkeep_and_sacrifices_on_the_last() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([WANING_WURM]).mana_pool(mana![3, B]), P2]);
        let [wurm] = game.player(p1).cards_in(HAND).exactly::<1>(WANING_WURM)?;
        game.play([p1.cast(wurm).pass_priority(), p2.pass_priority()])?;
        let [wurm] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WANING_WURM)?;
        let time_counters = |game: &MockGame| {
            game.get::<counters::Counters>(wurm).map_or(0, |held| held.get(vocabulary::TIME))
        };
        assert_eq!(time_counters(&game), 2);

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(time_counters(&game), 1);

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(time_counters(&game), 0);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(wurm).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn fading_removes_a_fade_counter_each_upkeep_and_sacrifices_when_it_cant() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([BLASTODERM]).mana_pool(mana![2, G, G]), P2]);
        let [blastoderm] = game.player(p1).cards_in(HAND).exactly::<1>(BLASTODERM)?;
        game.play([p1.cast(blastoderm).pass_priority(), p2.pass_priority()])?;
        let [blastoderm] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLASTODERM)?;
        let fade_counters = |game: &MockGame| {
            game.get::<counters::Counters>(blastoderm).map_or(0, |held| held.get(vocabulary::FADE))
        };
        assert_eq!(fade_counters(&game), 3);

        for remaining in [2, 1, 0] {
            game.play([p1.end_turn(), p2.end_turn()])?;
            game.play([p2.end_turn(), p1.end_turn()])?;
            game.play([p1.pass_to(turns::Step::Upkeep)])?;
            game.play([p1.pass_priority(), p2.pass_priority()])?;
            assert_eq!(fade_counters(&game), remaining);
        }

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(blastoderm).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn cumulative_upkeep_pays_when_accepted_and_keeps_the_permanent() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(1, turns::Step::Untap).players([
            P1.battlefield([FLOW_OF_MAGGOTS, FOREST]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [flow] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLOW_OF_MAGGOTS)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let age_counters = |game: &MockGame| {
            game.get::<counters::Counters>(flow).map_or(0, |held| held.get(vocabulary::AGE))
        };

        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            age_counters(&game),
            1,
            "702.24a: the counter is put before the choice"
        );
        game.play([p1.accept()])?;
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "118.12: the cost is held until the payer taps a mana source"
        );
        assert!(!game.is_tapped(forest));

        game.act(p1, actions::Action::PassPriority)?;
        game.act(p2, actions::Action::cast(bolt.into()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: bolt.into() }),
            "117.2e: no player has priority while the ability is resolving"
        );

        game.play([p1.activate_ability(forest.ability())])?;
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "the cost was paid"
        );
        assert!(game.is_tapped(forest));
        assert!(game.card(flow).is_in(BATTLEFIELD).of(p1));

        game.play([p1.pass_priority()])?;
        assert_eq!(
            game.priority_player(),
            Some(p2.id),
            "117.3b: the active player receives priority after the ability resolves"
        );
        Ok(())
    }

    #[test]
    fn cumulative_upkeep_sacrifices_without_a_question_when_it_cant_pay() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::Untap)
            .players([P1.battlefield([FLOW_OF_MAGGOTS]), P2]);
        let [flow] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLOW_OF_MAGGOTS)?;

        game.play([p1.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority()])?;

        assert!(
            game.pending_choice().is_none(),
            "608.2d: nothing can pay, so no question"
        );
        assert!(game.moved(flow).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn echo_triggers_only_in_the_first_upkeep_after_it_came_under_control() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([POUNCING_JAGUAR]).mana_pool(mana![G]).battlefield([FOREST]),
            P2,
        ]);
        let [jaguar] = game.player(p1).cards_in(HAND).exactly::<1>(POUNCING_JAGUAR)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

        game.play([p1.cast(jaguar).pass_priority(), p2.pass_priority()])?;
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(POUNCING_JAGUAR)?;

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "702.30a: echo triggers at P1's first upkeep after the Jaguar came under P1's control"
        );
        game.play([p1.accept()])?;
        game.play([p1.activate_ability(forest.ability())])?;
        assert!(
            game.card(jaguar).is_in(BATTLEFIELD).of(p1),
            "118.12a: the echo cost was paid, so the Jaguar is not sacrificed"
        );

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_none(),
            "702.30a: no echo at a later upkeep; it came under control before the last one"
        );
        assert_eq!(game.trigger_sources().len(), 0);
        assert!(game.card(jaguar).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn echo_sacrifices_when_its_controller_cannot_pay() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([POUNCING_JAGUAR]).mana_pool(mana![G]), P2]);
        let [jaguar] = game.player(p1).cards_in(HAND).exactly::<1>(POUNCING_JAGUAR)?;
        game.play([p1.cast(jaguar).pass_priority(), p2.pass_priority()])?;
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(POUNCING_JAGUAR)?;

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_none(),
            "608.2d: nothing can pay the echo cost, so no question is asked"
        );
        assert!(game.moved(jaguar).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn echo_triggers_again_after_control_returns() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ACT_OF_TREASON]).mana_pool(mana![2, R]),
            P2.battlefield([POUNCING_JAGUAR, FOREST]),
        ]);
        let [act] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [jaguar] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(POUNCING_JAGUAR)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

        game.play([
            p1.cast(act).targeting(jaguar).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.get::<cards::Controller>(jaguar),
            Some(cards::Controller(p1.id)),
            "613.1b: Act of Treason gives P1 control until end of turn"
        );

        game.play([p1.end_turn(), p2.end_turn()])?;
        assert!(
            game.did_rows::<events::GainControl>().iter().any(|row| {
                row.arg == *events::GainControl::PLAYER
                    && row.value == frogmyr::Value::Entity((*p2.id).to_bits())
            }),
            "514.2/613.1b: control returned to P2 at cleanup"
        );

        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.trigger_sources(),
            vec![*jaguar],
            "702.30a: echo is on the stack at P2's upkeep"
        );
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "608.2d/118.12a: P2 may pay the echo cost when it resolves"
        );
        game.play([p2.accept()])?;
        game.play([p2.activate_ability(forest.ability())])?;
        assert!(game.card(jaguar).is_in(BATTLEFIELD).of(p2));
        Ok(())
    }

    const IMPENDING_FORM: vocabulary::terms::CastForm = vocabulary::terms::CastForm::Alternative(
        vocabulary::terms::KeywordId("702.176a/impending"),
    );

    #[test]
    fn impending_cast_enters_with_time_counters_and_is_not_a_creature_until_the_last_is_removed()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([OVERLORD_OF_THE_BOILERBILGES]).mana_pool(mana![2, R, R]),
            P2,
        ]);
        let [overlord] =
            game.player(p1).cards_in(HAND).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
        game.play([
            p1.cast_in_form(overlord, IMPENDING_FORM).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
        let time_counters = |game: &MockGame| {
            game.get::<counters::Counters>(entered).map_or(0, |held| held.get(vocabulary::TIME))
        };
        assert_eq!(
            time_counters(&game),
            4,
            "702.176a: if you chose to pay this permanent’s impending cost, it enters with four time counters"
        );
        assert!(
            !game.has::<cards::Creature>(entered),
            "702.176a: as long as its impending cost was paid and it has a time counter, it’s not a creature"
        );
        assert_eq!(
            game.pt(entered),
            None,
            "702.176a: not a creature, so no power or toughness"
        );

        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p2),
            16,
            "702.176a: the enters ability still triggers while it is not a creature"
        );

        for remaining in [3, 2, 1, 0] {
            loop {
                game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
                if game.turn().step == turns::Step::End && game.turn().active == p1.id {
                    break;
                }
                game.pass_priority()?;
                game.pass_priority()?;
            }
            game.pass_priority()?;
            game.pass_priority()?;
            assert_eq!(
                time_counters(&game),
                remaining,
                "702.176a: at the beginning of your end step, remove a time counter from it"
            );
        }
        assert!(
            game.has::<cards::Creature>(entered),
            "702.176a: with no time counter left, it is a creature again"
        );
        assert_eq!(game.pt(entered), Some(crate::pt!(5, 5)));
        Ok(())
    }

    #[test]
    fn casting_for_the_mana_cost_enters_as_a_creature_with_no_time_counters() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([OVERLORD_OF_THE_BOILERBILGES]).mana_pool(mana![4, R, R]),
            P2,
        ]);
        let [overlord] =
            game.player(p1).cards_in(HAND).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
        game.play([p1.cast(overlord).decline()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "702.176a: declining the impending cost"
        );
        for _ in 0..20 {
            if game.stack().has_trigger(OVERLORD_OF_THE_BOILERBILGES.trigger()) {
                break;
            }
            game.pass_priority()?;
        }
        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
        assert!(
            game.has::<cards::Creature>(entered),
            "702.176a: cast for its mana cost, it is a creature as it enters"
        );
        assert_eq!(game.pt(entered), Some(crate::pt!(5, 5)));
        assert_eq!(
            game.get::<counters::Counters>(entered).map_or(0, |held| held.get(vocabulary::TIME)),
            0,
            "702.176a: no time counters without paying the impending cost"
        );
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 16, "the enters ability deals 4 damage");
        Ok(())
    }

    #[test]
    fn bloodhall_ooze_keeps_each_upkeep_ability_with_its_own_condition() -> TestResult {
        const BOG_WRAITH: Card = Card::from_reference(vocabulary::testing::BOG_WRAITH);
        let (mut game, [p1, _]) = MockGame::builder().turn(1, turns::Step::Untap).players([
            P1.battlefield([BLOODHALL_OOZE, BOG_WRAITH, GRIZZLY_BEARS]),
            P2,
        ]);
        let [ooze] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLOODHALL_OOZE)?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.tick();
        game.tick();
        let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
            panic!("expected P1 to order the two upkeep triggers (603.3b)");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(
            instances.len(),
            2,
            "603.2: both upkeep abilities trigger, because a black and a green permanent are each true"
        );
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        assert_eq!(game.trigger_sources(), vec![*ooze, *ooze]);

        let (mut game, [p1, _]) = MockGame::builder()
            .turn(1, turns::Step::Untap)
            .players([P1.battlefield([BLOODHALL_OOZE, GRIZZLY_BEARS]), P2]);
        let [ooze] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BLOODHALL_OOZE)?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.trigger_sources(),
            vec![*ooze],
            "603.4: only the green-permanent ability's condition is true, so only it triggers"
        );
        Ok(())
    }
}
