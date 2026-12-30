use bevy::prelude::{Commands, Entity, Query, ResMut, With};

use crate::StateBasedActionsPerformed;
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;

/// 704.3. Whenever a player would get priority (see rule 117, “Timing and Priority”), the game
/// checks for any of the listed conditions for state-based actions, then performs all applicable
/// state-based actions simultaneously as a single event. If any state-based actions are performed
/// as a result of a check, the check is repeated; otherwise all triggered abilities that are
/// waiting to be put on the stack are put on the stack, then the check is repeated. Once no more
/// state-based actions have been performed as the result of a check and no triggered abilities are
/// waiting to be put on the stack, the appropriate player gets priority. This process also occurs
/// during the cleanup step (see rule 514), except that if no state-based actions are performed as
/// the result of the step’s first check and no triggered abilities are waiting to be put on the
/// stack, then no player gets priority and the step ends.
///
/// # See also
///
/// 702.179a Start your engines! is a static ability. If a player controls a permanent with start
/// your engines! and that player has no speed, their speed becomes 1. This is a state-based
/// action. See rule 704.
///
/// # See also
///
/// 704.5z If a player controls a permanent with start your engines! and that player has no speed,
/// that player’s speed becomes 1. See rule 702.179, “Start Your Engines!”
///
/// # Notes
///
/// WHEN: this system runs in `StateBasedActions`, the pass 704.3 checks before priority. It
/// performs every state-based ability (`state_based(..)`) of every permanent a player still in
/// the game controls: the conditions are all checked first, with the permanent as each ability's
/// source so "you" is its controller, and the effects are then performed through the effect
/// performer, which announces their events for the pipeline. The same effect for the same player
/// is performed once per check, however many permanents carry it, so two permanents with start
/// your engines! raise their controller's speed once, as 702.179a/704.5z state the condition per
/// player. Performing any of them sets `StateBasedActionsPerformed`, so 117.5/704.3 repeats the
/// check. Nothing is put on the stack.
pub fn r704_3_state_based_abilities(
    mut commands: Commands,
    mut performed: ResMut<StateBasedActionsPerformed>,
    players: players::Players,
    permanents: Query<(Entity, &cards::Controller), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let mut to_perform: Vec<(Entity, magic_vocabulary::terms::StateBased)> = Vec::new();
    let mut performed_effects: Vec<(players::PlayerId, magic_vocabulary::logic::Effect)> =
        Vec::new();
    for player in players.still_in_the_game() {
        for (permanent, _) in permanents.iter().filter(|(_, held)| ***held == player.id) {
            let context = events::AbilityContext {
                spell_or_ability: permanent,
            };
            for ability in answers.characteristics(permanent, false).state_based_abilities {
                if performed_effects.contains(&(player.id, ability.then.clone())) {
                    continue;
                }
                if answers.eval(&ability.when, &context, Some(permanent)) {
                    performed_effects.push((player.id, ability.then.clone()));
                    to_perform.push((permanent, ability));
                }
            }
        }
    }
    if !to_perform.is_empty() {
        **performed = true;
    }
    for (permanent, ability) in to_perform {
        let context = events::AbilityContext {
            spell_or_ability: permanent,
        };
        let mut effect_context = rules::EffectContext::for_event(&context, &answers, &[], &[]);
        if !ability.cause.is_empty() {
            effect_context.cause = ability.cause;
        }
        bevy::log::trace!(
            target: "verdigris::704.3",
            ?permanent,
            cause = ?effect_context.cause,
            "state-based ability performed"
        );
        rules::EffectPerformer.perform_and_write(
            &ability.then,
            &effect_context,
            &mut commands,
            &[],
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::players;
    use crate::testing::*;

    #[test]
    fn controlling_a_start_your_engines_permanent_sets_speed_to_one() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.battlefield([BURNOUT_BASHTRONAUT, BURNOUT_BASHTRONAUT]),
            P2,
            P3,
        ]);
        game.pass_priority()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(1),
            "two start your engines! permanents raise their controller's speed once (702.179a, 704.3)"
        );
        assert_eq!(game.get::<players::Speed>(*p2), None);
        assert_eq!(game.get::<players::Speed>(*p3), None);
        Ok(())
    }
}
