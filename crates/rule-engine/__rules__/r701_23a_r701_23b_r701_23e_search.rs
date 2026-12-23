use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;
use vocabulary::logic::event::Event;
use vocabulary::terms;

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
/// Typecycling (702.29e) says “reveal it”, but the found card is not revealed yet: no revealed
/// marker exists for a card moving to a hidden zone.
///
/// A search zone written `LIBRARY.of(YOU)` names the ability's controller, but the searching
/// player is the one who searches (701.23a): a target player searching (702.124i, “search their
/// library”) searches their own library, so a zone owned by `YOU` is rebuilt for the searching
/// player before candidates are built from it.
///
/// The instructions after a search choice in the same effect settle before the answer: the
/// performer writes the `Search` and the following kinds in one pass, so a following instruction
/// (Brave the Wilds' shuffle) runs before the found card is chosen. That differs from 608.2c,
/// "follows its instructions in the order written". The untargeted `Choose` waits for its answer
/// (608.2d, `r608_2d_choose_on_resolution`); searching does not yet. No ignored test stands for
/// it yet: Brave the Wilds' shuffle-before-the-pick changes no card's contents, so no observable
/// `MockGame` assertion reaches the difference today.
pub fn r701_23a_r701_23b_r701_23e_search() -> ScheduleConfigs<ScheduleSystem> {
    (ask_which_cards, find_chosen_cards).chain()
}

fn ask_which_cards(
    mut searches: MessageReader<Resolve<events::Search>>,
    mut asks: MessageWriter<actions::Ask>,
    players: players::Players,
) {
    for search in searches.read() {
        let Some(affected) =
            players.still_in_the_game().into_iter().find(|player| player.id == search.player)
        else {
            continue;
        };
        let zone = zone_of_searching_player(search.zone, affected.id);
        let destination = zone_of_searching_player(search.destination, affected.id);
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: events::search::SEARCH,
            player: affected.id,
            source: Some(search.source),
            among: actions::Candidates::Matching {
                filter: effects::Filter::from_in_zone(zone) & search.filter.clone(),
                context: events::AbilityContext {
                    spell_or_ability: search.source,
                },
                check: actions::CandidateCheck::Search(Box::new(actions::SearchCheck {
                    cause: search.cause,
                    count: search.count,
                    filter: search.filter.clone(),
                    zone,
                    destination,
                })),
            },
            count: actions::Count::up_to(search.count),
            ordered: false,
        })));
    }
}

fn zone_of_searching_player(zone: terms::Zone, player: players::PlayerId) -> terms::Zone {
    match zone {
        terms::Zone::Owned { name, of } if of == terms::Subject::One(terms::arg_ref::YOU) => {
            terms::Zone::Owned {
                name,
                of: terms::Subject::One(terms::ArgRef::Entity(*player)),
            }
        }
        other => other,
    }
}

fn find_chosen_cards(
    mut answers: MessageReader<actions::Answered>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_searches: MessageWriter<Did<events::Search>>,
    lookup: zones::ZoneLookup,
    rules: rules::Rules,
) {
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
        let Some(to) = lookup.find(
            zones::ZoneName::from(search.destination),
            Some(choice.player),
        ) else {
            continue;
        };
        let mut found = Vec::new();
        for &card in chosen {
            let Ok(from) = rules.in_zone.get(card) else {
                continue;
            };
            moves.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object: card,
                to,
                from: Some(**from),
                cause: events::Search::ID,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                then: None,
            }));
            found.push(card);
        }
        did_searches.write(Did(events::Search {
            player: choice.player,
            cause: search.cause,
            source: choice.source.unwrap_or(Entity::PLACEHOLDER),
            count: search.count,
            filter: search.filter.clone(),
            zone: search.zone,
            destination: search.destination,
            found,
        }));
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
                    count: 1,
                    filter: effects::creature(),
                    zone: LIBRARY.of(YOU),
                    destination: HAND.of(YOU),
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
}
