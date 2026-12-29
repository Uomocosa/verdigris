use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, ResMut};

use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;

/// 701.23a To search for a card in a zone, look at all cards in that zone (even if it’s a hidden
/// zone) and find a card that matches the given description.
///
/// 701.23b If a player is searching a hidden zone for cards with a stated quality, such as a card
/// with a certain card type or color, that player isn’t required to find some or all of those cards
/// even if they’re present in that zone.
///
/// 701.23e If the effect that contains the search instruction doesn’t also contain instructions to
/// reveal the found card(s), then they’re not revealed.
///
/// # Notes
///
/// An effect that says “reveal it” after finding (typecycling, 702.29e; transmute, 702.53a)
/// reveals in its `then`, before the found card moves (701.20a, `events::Reveal`); the search
/// itself reveals nothing (701.23e above), and no revealed marker is kept.
///
/// Candidates are built in the context of the resolving spell or ability (`search.spell`), so a
/// zone written for the searching player as that ability's target player (`LIBRARY.of(player)`,
/// 702.124i, “search their library”) resolves to that player's library, and `YOU` to the
/// controller who is searching for themselves.
///
/// The instructions after a search settle after the answer, as the untargeted `Choose` does
/// (608.2c, "follows its instructions in the order written"): the rest waits in the same hold
/// as the untargeted `Choose` (`ResolutionMayState::answer_choose`), and `find_chosen_cards`
/// releases it once the found cards have moved. Brave the Wilds' shuffle therefore runs after
/// the pick.
///
/// Known bug: if the searching player leaves the game while the search pick is pending
/// (800.4a), nothing releases the held rest, so nobody ever gets priority again.
/// Expected: 800.4a, the player's objects leave and priority passes on in the game that
/// continues without them; the ignored test
/// `a_player_who_leaves_during_a_search_does_not_stop_the_game` below records it.
///
/// The found cards are handed to the search's `then` once, all together, as `Created` (a `put`
/// of them moves them); nothing found applies nothing.
/// The follow-up runs with the searching player as its controller, and a zone it names for that
/// player (702.124i's `HAND.of(player)`) resolves from the ability that searched.
pub fn r701_23a_r701_23b_r701_23e_search() -> ScheduleConfigs<ScheduleSystem> {
    (ask_which_cards, find_chosen_cards).chain()
}

fn ask_which_cards(
    mut searches: MessageReader<Resolve<events::Search>>,
    mut asks: MessageWriter<actions::Ask>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    players: players::Players,
) {
    let may = may.as_mut();
    for search in searches.read() {
        let Some(affected) =
            players.still_in_the_game().into_iter().find(|player| player.id == search.player)
        else {
            if may.answer_choose(search.spell) {
                resolutions.write(stack::Resolution(search.spell));
            }
            continue;
        };
        let zone = search.zone;
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: events::search::SEARCH,
            player: affected.id,
            source: Some(search.source),
            among: actions::Candidates::Matching {
                filter: effects::Filter::from_in_zone(zone) & search.filter.clone(),
                context: events::AbilityContext {
                    spell_or_ability: search.spell,
                },
                check: actions::CandidateCheck::Search(Box::new(actions::SearchCheck {
                    cause: search.cause,
                    spell: search.spell,
                    count: search.count,
                    filter: search.filter.clone(),
                    zone,
                    then: search.then.clone(),
                })),
            },
            count: actions::Count::up_to(search.count),
            ordered: false,
        })));
    }
}

fn find_chosen_cards(
    mut answers: MessageReader<actions::Answered>,
    mut did_searches: MessageWriter<Did<events::Search>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut commands: Commands,
    rules: rules::Rules,
) {
    let may = may.as_mut();
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::search::SEARCH {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let actions::Candidates::Matching {
            check: actions::CandidateCheck::Search(search),
            ..
        } = &choice.among
        else {
            continue;
        };
        let source = choice.source.unwrap_or(Entity::PLACEHOLDER);
        let found: Vec<Entity> =
            chosen.iter().copied().filter(|card| rules.in_zone.get(*card).is_ok()).collect();
        if !found.is_empty()
            && let Some(then) = search.then.as_deref()
        {
            rules::FollowUp::new(source, choice.player, search.cause, found.clone()).perform(
                then,
                &rules,
                &mut commands,
            );
        }
        did_searches.write(Did(events::Search {
            player: choice.player,
            cause: search.cause,
            source,
            spell: search.spell,
            count: search.count,
            filter: search.filter.clone(),
            zone: search.zone,
            then: search.then.clone(),
            found,
        }));
        if may.answer_choose(search.spell) {
            resolutions.write(stack::Resolution(search.spell));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use vocabulary::logic::event::Event;

    use crate::YOU;
    use crate::actions;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::{HAND, LIBRARY};

    #[test]
    fn a_library_card_is_a_candidate_only_inside_a_search() -> TestResult {
        let (game, [p1, _p2]) = MockGame::new([P1.library([MOUNTAIN]), P2]);
        let [mountain] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MOUNTAIN)?;
        assert!(game.card(mountain).is_in(LIBRARY).of(p1));
        assert!(!game.card(mountain).is_in(HAND).of(p1));
        let (mut game, [p1, _p2]) = MockGame::new([P1.library([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let filter = effects::Filter::from_in_zone(LIBRARY.of(YOU));
        let context = events::AbilityContext {
            spell_or_ability: *p1,
        };
        let outside_search = actions::PickChoice {
            id: actions::ChoiceId("may"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: filter.clone(),
                context,
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::up_to(1),
            ordered: false,
        };
        let inside_search = actions::PickChoice {
            id: events::search::SEARCH,
            player: p1.id,
            source: None,
            among: actions::Candidates::Matching {
                filter,
                context,
                check: actions::CandidateCheck::Search(Box::new(actions::SearchCheck {
                    cause: events::Search::ID,
                    spell: bevy::prelude::Entity::PLACEHOLDER,
                    count: 1,
                    filter: effects::creature(),
                    zone: LIBRARY.of(YOU),
                    then: None,
                })),
            },
            count: actions::Count::up_to(1),
            ordered: false,
        };
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let outside =
                    datalog::Solver::pick_candidates(&answers, &outside_search, p1.id).unwrap();
                assert!(
                    !outside.iter().any(|(candidate, _)| *candidate == *bears),
                    "401.2: a library card is not a candidate outside a search"
                );
                let inside =
                    datalog::Solver::pick_candidates(&answers, &inside_search, p1.id).unwrap();
                assert!(
                    inside.contains(&(*bears, rules::Legality::Legal)),
                    "701.23a: the searching player can find a card in their library"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "known bug: a player who leaves during a library search leaves the game stuck with nobody getting priority again; expected: 800.4a, the game continues without them and priority passes on; fix: one general release for every held request when its player has left, instead of one sweep per rule file"]
    fn a_player_who_leaves_during_a_search_does_not_stop_the_game() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.battlefield([FOREST]).hand([BRAVE_THE_WILDS]).library([FOREST]).mana_pool(mana![G]),
            P2,
            P3,
        ]);
        let [brave] = game.player(p1).cards_in(HAND).exactly::<1>(BRAVE_THE_WILDS)?;
        game.play([p1.cast(brave).decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
        for _ in 0..20 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "the search choice is pending"
        );

        game.play([p1.concede()])?;
        for _ in 0..300 {
            if game.turn().number > 1 {
                break;
            }
            if game.priority().holder.is_some() {
                game.pass_priority_all()?;
            } else {
                game.tick();
            }
        }

        assert_eq!(
            game.turn().number,
            2,
            "800.4a: the game goes on after the searching player leaves"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "800.4a: the caster's spell left the game with them"
        );
        Ok(())
    }
}
