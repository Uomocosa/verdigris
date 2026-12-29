use std::collections::BTreeSet;

use bevy::prelude::Entity;

use crate::COMMANDER_RETURN;
use crate::MAY;
use crate::actions;

pub fn shared_question(queue: &actions::AskQueue) -> Vec<usize> {
    let Some(first_ask) = queue.first() else {
        return Vec::new();
    };
    let mut group = vec![0];
    let first_choice: &actions::Choice = first_ask;
    let actions::Choice::Pick(first) = first_choice else {
        return group;
    };
    let allows_all = |pick: &actions::PickChoice| {
        pick.fixed().is_some_and(|candidates| {
            usize::try_from(pick.count.max).is_ok_and(|max| candidates.len() <= max)
        })
    };
    let Some(first_candidates) = first.fixed() else {
        return group;
    };
    let shareable = first.id == MAY || first.id == COMMANDER_RETURN;
    if !shareable || first_candidates.is_empty() || first.count.min != 0 || !allows_all(first) {
        return group;
    }
    let mut offered: BTreeSet<Entity> = first_candidates.clone();
    for (index, ask) in queue.iter().enumerate().skip(1) {
        let asked: &actions::Choice = ask;
        let actions::Choice::Pick(next) = asked else {
            continue;
        };
        let Some(candidates) = next.fixed() else {
            continue;
        };
        let joins = next.player == first.player
            && next.id == first.id
            && next.count.min == 0
            && !candidates.is_empty()
            && allows_all(next)
            && offered.is_disjoint(candidates)
            && (first.id == COMMANDER_RETURN || next.source == first.source);
        if joins {
            offered.extend(candidates.iter().copied());
            group.push(index);
        }
    }
    group
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::players;
    use crate::testing::*;

    use super::shared_question;

    #[test]
    fn test_usage() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let queue = actions::AskQueue(vec![actions::Ask(actions::Choice::Pick(
            actions::PickChoice {
                id: actions::ChoiceId("may"),
                player: p1.id,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::up_to(1),
                ordered: false,
            },
        ))]);
        assert_eq!(shared_question(&queue), vec![0]);
        assert_eq!(
            shared_question(&actions::AskQueue::default()),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn disjoint_may_asks_of_one_player_share_one_question() {
        let (game, [p1, p2, ..]) = MockGame::new([P1, P2, P3]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let second = game.zone_entity(p1, HAND).unwrap();
        let other = game.zone_entity(p2, BATTLEFIELD).unwrap();
        let may = |player: players::PlayerId, options: BTreeSet<bevy::prelude::Entity>| {
            actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId("may"),
                player,
                source: None,
                among: actions::Candidates::Fixed(options),
                count: actions::Count::up_to(1),
                ordered: false,
            }))
        };
        let queue = actions::AskQueue(vec![
            may(p1.id, BTreeSet::from([first])),
            may(p1.id, BTreeSet::from([second])),
            may(p2.id, BTreeSet::from([other])),
        ]);
        assert_eq!(shared_question(&queue), vec![0, 1]);
    }

    #[test]
    fn asks_about_the_same_candidates_are_asked_one_after_the_other() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let second = game.zone_entity(p1, HAND).unwrap();
        let both = BTreeSet::from([first, second]);
        let may = || {
            actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId("may"),
                player: p1.id,
                source: None,
                among: actions::Candidates::Fixed(both.clone()),
                count: actions::Count::up_to(1),
                ordered: false,
            }))
        };
        let queue = actions::AskQueue(vec![may(), may()]);
        assert_eq!(shared_question(&queue), vec![0]);
    }

    #[test]
    fn only_shareable_asks_join_one_question() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let second = game.zone_entity(p1, HAND).unwrap();
        let pick = |id: actions::ChoiceId,
                    source: Option<bevy::prelude::Entity>,
                    options: BTreeSet<bevy::prelude::Entity>| {
            actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id,
                player: p1.id,
                source,
                among: actions::Candidates::Fixed(options),
                count: actions::Count::up_to(1),
                ordered: false,
            }))
        };
        let devour = actions::ChoiceId("702.82a/devour");
        let queue = actions::AskQueue(vec![
            pick(devour, Some(first), BTreeSet::from([first])),
            pick(devour, Some(second), BTreeSet::from([second])),
        ]);
        assert_eq!(
            shared_question(&queue),
            vec![0],
            "a devour ask is not marked shareable: it never joins another question"
        );
        let queue = actions::AskQueue(vec![
            pick(
                actions::ChoiceId("may"),
                Some(first),
                BTreeSet::from([first]),
            ),
            pick(
                actions::ChoiceId("may"),
                Some(second),
                BTreeSet::from([second]),
            ),
        ]);
        assert_eq!(
            shared_question(&queue),
            vec![0],
            "may asks of different sources keep their source: rebound and miracle match on it"
        );
        let queue = actions::AskQueue(vec![
            pick(
                crate::COMMANDER_RETURN,
                Some(first),
                BTreeSet::from([first]),
            ),
            pick(
                crate::COMMANDER_RETURN,
                Some(second),
                BTreeSet::from([second]),
            ),
        ]);
        assert_eq!(
            shared_question(&queue),
            vec![0, 1],
            "the 903.9a commander choice shares one question: its candidate is its source"
        );
    }
}
