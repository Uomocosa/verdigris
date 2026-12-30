use bevy::prelude::{Entity, MessageWriter, Query, Res, ResMut, With};

use crate::Attempt;
use crate::LORE;
use crate::StateBasedActionsPerformed;
use crate::abilities;
use crate::cards;
use crate::counters;
use crate::events;
use crate::rules;
use crate::stack;

const CAUSE: rules::EventId = rules::EventId("714.4/sacrifice-saga");

/// 714.4. If the number of lore counters on a Saga permanent with one or more chapter
/// abilities is greater than or equal to its final chapter number, and it isn’t the source
/// of a chapter ability that has triggered but not yet left the stack, that Saga’s
/// controller sacrifices it. This state-based action doesn’t use the stack.
///
/// # See also
///
/// 704.5s If the number of lore counters on a Saga permanent with one or more chapter
/// abilities is greater than or equal to its final chapter number and it isn’t the source
/// of a chapter ability that has triggered but not yet left the stack, that Saga’s
/// controller sacrifices it. See rule 714, “Saga Cards.”
///
/// # Notes
///
/// “isn’t the source of a chapter ability that has triggered but not yet left the stack”:
/// any triggered ability of the Saga waiting in the trigger queue or on the stack holds the
/// sacrifice, because an ability on the stack no longer carries its chapter number. A Saga
/// with a non-chapter triggered ability pending at its final count is delayed by that too.
///
/// Love Song of Night and Day III (“Put a +1/+1 counter on each of up to two target
/// creatures”) uses `target_up_to(2, creature())`: zero, one or two targets are legal,
/// and each chosen target gets a counter.
pub fn r714_4_sacrifice_saga(
    mut sacrifices: MessageWriter<Attempt<events::Sacrifice>>,
    mut performed: ResMut<StateBasedActionsPerformed>,
    queue: Res<stack::TriggerQueue>,
    on_stack: Query<&stack::AbilityOnStack>,
    sagas: Query<(Entity, &cards::Controller), With<cards::OnBattlefield>>,
    held: Query<&counters::Counters>,
    answers: rules::Rules,
) {
    let queue = queue.into_inner();
    let chapters_waiting: Vec<Entity> = queue.iter().map(|trigger| trigger.source).collect();
    for (saga, controller) in &sagas {
        let final_chapter = answers
            .characteristics(saga, false)
            .triggered_abilities
            .iter()
            .filter_map(abilities::TriggeredAbility::chapter_number)
            .max();
        let Some(final_chapter) = final_chapter else {
            continue;
        };
        let lore = held.get(saga).map_or(0, |held| held.get(LORE));
        if lore < final_chapter {
            continue;
        }
        let chapter_on_stack = chapters_waiting.contains(&saga)
            || on_stack
                .iter()
                .any(|ability| ability.source == saga && ability.activation.is_none());
        bevy::log::trace!(
            target: "verdigris::714.4",
            ?saga,
            lore,
            final_chapter,
            chapter_on_stack,
            "Saga sacrifice check"
        );
        if chapter_on_stack {
            continue;
        }
        sacrifices.write(Attempt(events::Sacrifice {
            permanent: saga,
            cause: CAUSE,
            player: **controller,
            source: saga,
        }));
        **performed = true;
    }
}

#[cfg(test)]
mod tests {
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::actions;
    use crate::counters;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn saga_is_sacrificed_only_after_its_final_chapter_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([LOVE_SONG_OF_NIGHT_AND_DAY])
                .mana_pool(mana![2, W]),
            P2,
        ]);
        let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;

        let Some(actions::Choice::Modes(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to choose a starting chapter as the Saga enters");
        };
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.legal, [0, 1, 2].into_iter().collect());
        game.play([TestPlayerActions::of(p1).choose_modes(&[2])])?;

        let [entered] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        let lore = game
            .get::<counters::Counters>(entered)
            .map_or(0, |held| held.get(magic_vocabulary::LORE));
        assert_eq!(
            lore, 3,
            "702.155b: it enters with the chosen number of lore counters"
        );
        assert!(
            game.target_choice().is_some(),
            "chapter III needs its targets"
        );
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(LOVE_SONG_OF_NIGHT_AND_DAY),
            "714.4: not sacrificed while its final chapter has not left the stack"
        );

        game.play([TestPlayerActions::of(p1).targeting(vec![bears_1.into(), bears_2.into()])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        let _ = (bears_1, bears_2);
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(LOVE_SONG_OF_NIGHT_AND_DAY),
            "714.4: sacrificed once the final chapter has resolved"
        );
        assert!(game.moved(entered).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn final_chapter_puts_a_counter_on_each_of_two_targets() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([LOVE_SONG_OF_NIGHT_AND_DAY])
                .mana_pool(mana![2, W]),
            P2,
        ]);
        let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).choose_modes(&[2])])?;
        game.play([TestPlayerActions::of(p1).targeting(vec![bears_1.into(), bears_2.into()])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        for bears in [bears_1, bears_2] {
            assert_eq!(
                game.get::<counters::Counters>(bears).map_or(0, |held| held.get(PLUS_ONE_PLUS_ONE)),
                1,
                "III: a +1/+1 counter on each target creature"
            );
        }
        Ok(())
    }

    #[test]
    fn final_chapter_puts_a_counter_on_one_of_up_to_two_targets() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([LOVE_SONG_OF_NIGHT_AND_DAY])
                .mana_pool(mana![2, W]),
            P2,
        ]);
        let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).choose_modes(&[2])])?;
        game.play([TestPlayerActions::of(p1).targeting(vec![bears_1.into()])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(
            game.get::<counters::Counters>(bears_1).map_or(0, |held| held.get(PLUS_ONE_PLUS_ONE)),
            1,
            "III: the one chosen target gets a +1/+1 counter"
        );
        assert_eq!(
            game.get::<counters::Counters>(bears_2).map_or(0, |held| held.get(PLUS_ONE_PLUS_ONE)),
            0,
            "III: an untargeted creature gets none"
        );
        Ok(())
    }

    #[test]
    fn final_chapter_with_no_target_is_legal_and_does_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LOVE_SONG_OF_NIGHT_AND_DAY]).mana_pool(mana![2, W]),
            P2,
        ]);
        let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).choose_modes(&[2])])?;
        assert!(
            game.target_choice().is_some(),
            "III: up to two targets may be chosen, including none"
        );
        game.play([TestPlayerActions::of(p1).targeting(vec![])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(LOVE_SONG_OF_NIGHT_AND_DAY),
            "714.4: sacrificed once the final chapter has resolved"
        );
        Ok(())
    }
}
