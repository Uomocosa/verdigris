use crate::STACK;
use bevy::prelude::{Commands, MessageReader, Query};

use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 608.2a If a triggered ability has an intervening “if” clause, it checks whether the clause’s
/// condition is true. If it isn’t, the ability is removed from the stack and does nothing.
/// Otherwise, it continues to resolve. See rule 603.4.
///
/// # See also
///
/// 603.4. A triggered ability may read “When/Whenever/At [trigger event], if [condition],
/// [effect].” When the trigger event occurs, the ability checks whether the stated condition is
/// true. The ability triggers only if it is; otherwise it does nothing. If the ability triggers, it
/// checks the stated condition again as it resolves. If the condition isn’t true at that time, the
/// ability is removed from the stack and does nothing. Note that this mirrors the check for legal
/// targets. This rule is referred to as the “intervening ‘if’ clause” rule. (The word “if” has only
/// its normal English meaning anywhere else in the text of a card; this rule only applies to an
/// “if” that immediately follows a trigger condition.)
///
/// 603.10. Normally, objects that exist immediately after an event are checked to see if the event
/// matched any trigger conditions, and continuous effects that exist at that time are used to
/// determine what the trigger conditions are and what the objects involved in the event look like.
/// However, some triggered abilities are exceptions to this rule; the game “looks back in time” to
/// determine if those abilities trigger, using the existence of those abilities and the appearance
/// of objects immediately prior to the event. The list of exceptions is as follows:
///
/// 603.10a Some zone-change triggers look back in time. These are leaves-the-battlefield abilities,
/// abilities that trigger when a card leaves a graveyard, and abilities that trigger when an object
/// that all players can see is put into a hand or library.
///
/// 702.79a Persist is a triggered ability. “Persist” means “When this permanent is put into a
/// graveyard from the battlefield, if it had no -1/-1 counters on it, return it to the battlefield
/// under its owner’s control with a -1/-1 counter on it.”
///
/// 702.93a Undying is a triggered ability. “Undying” means “When this permanent is put into a
/// graveyard from the battlefield, if it had no +1/+1 counters on it, return it to the battlefield
/// under its owner’s control with a +1/+1 counter on it.”
///
/// # Notes
///
/// The look-back mark is decided when the ability triggers, from the trigger's definition (`DIE`
/// and `LEAVE_THE_BATTLEFIELD`, the leaves-the-battlefield category of 603.10a), not from the event
/// id or the shape of the intervening condition. 603.10a also lists
/// “abilities that trigger when a card leaves a graveyard” and “abilities that trigger when an
/// object that all players can see is put into a hand or library”, but no trigger rule reads those
/// zone changes yet; step and attack triggers stay live at resolution. This is a CR gap until those
/// triggers exist, not a simplification of the look-back mechanism.
pub fn r608_2a_intervening_if(
    mut resolutions: MessageReader<stack::Resolution>,
    mut commands: Commands,
    abilities: Query<(&stack::AbilityOnStack, &zones::InZone)>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for resolution in resolutions.read() {
        let spell = **resolution;
        let Ok((ability, in_zone)) = abilities.get(spell) else {
            continue;
        };
        if !zones.contains(STACK, **in_zone) {
            continue;
        }
        let Some(condition) = ability.intervening_if.clone() else {
            continue;
        };
        let context = events::AbilityContext {
            spell_or_ability: spell,
        };
        let holds = if ability.looks_back {
            answers.eval_for_trigger(&condition, &context, None)
        } else {
            answers.eval(&condition, &context, None)
        };
        bevy::log::trace!(
            target: "verdigris::608.2a",
            source = ?ability.source,
            looks_back = ability.looks_back,
            holds,
            "intervening-if resolution check"
        );
        if !holds {
            commands.entity(spell).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn felidar_condition_is_rechecked_on_resolution() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(1, turns::Step::Untap).players([
            P1.battlefield([FELIDAR_SOVEREIGN]).life(40),
            P2.battlefield([MOUNTAIN]).hand([LIGHTNING_BOLT]),
        ]);
        let [sovereign] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FELIDAR_SOVEREIGN)?;
        let [mountain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.pass_priority(), p1.pass_priority()])?;
        assert_eq!(game.trigger_sources().len(), 1);
        game.play([
            p2.activate_ability(mountain.ability()).cast(bolt).targeting(p1).pass_priority(),
            p1.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p1), 37);
        assert!(!game.has_won(p1));
        assert!(game.card(sovereign).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }
}
