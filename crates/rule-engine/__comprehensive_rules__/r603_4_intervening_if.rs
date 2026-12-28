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
                    abilities::TriggerEvent::BeginningOfStep(expected, who)
                    | abilities::TriggerEvent::BeginningOfNext(expected, who) => {
                        **step == expected && {
                            let players: Vec<players::PlayerId> =
                                lives.iter().map(|(player, _)| players::PlayerId(player)).collect();
                            who.resolve(Some(controller), &players).contains(&state.turn.active)
                        }
                    }
                    abilities::TriggerEvent::Provided { .. }
                    | abilities::TriggerEvent::Immediately => false,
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

    use crate::ORDER_TRIGGERS;
    use crate::actions;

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
