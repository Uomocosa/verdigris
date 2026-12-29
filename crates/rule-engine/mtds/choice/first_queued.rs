use std::collections::BTreeSet;

use bevy::prelude::Entity;

use crate::actions;

pub fn first_queued(queue: &actions::AskQueue) -> Option<actions::Choice> {
    let first: &actions::Choice = queue.first()?;
    let actions::Choice::Pick(first_pick) = first else {
        return Some(first.clone());
    };
    let group = queue.shared_question();
    if group.len() <= 1 {
        return Some(first.clone());
    }
    let picks: Vec<&actions::PickChoice> = group
        .iter()
        .filter_map(|index| {
            let asked: &actions::Choice = queue.get(*index)?;
            match asked {
                actions::Choice::Pick(pick) => Some(pick),
                _ => None,
            }
        })
        .collect();
    let options: BTreeSet<Entity> =
        picks.iter().filter_map(|pick| pick.fixed()).flatten().copied().collect();
    let max: u32 = picks.iter().fold(0, |sum: u32, pick| sum.saturating_add(pick.count.max));
    let source = if picks.iter().all(|pick| pick.source == first_pick.source) {
        first_pick.source
    } else {
        None
    };
    Some(actions::Choice::Pick(actions::PickChoice {
        player: first_pick.player,
        id: first_pick.id,
        source,
        among: actions::Candidates::Fixed(options),
        count: actions::Count::up_to(max),
        ordered: false,
    }))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::testing::*;

    use super::first_queued;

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
        assert_eq!(
            first_queued(&queue),
            Some(actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId("may"),
                player: p1.id,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::up_to(1),
                ordered: false,
            }))
        );
    }

    #[test]
    fn consecutive_may_picks_of_one_player_and_event_group_in_queue_order() {
        let (game, [p1, p2, ..]) = MockGame::new([P1, P2, P3]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let second = game.zone_entity(p1, HAND).unwrap();
        let other = game.zone_entity(p2, BATTLEFIELD).unwrap();
        let event = actions::ChoiceId("may");
        let may = |options: BTreeSet<Entity>| {
            actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id: event,
                player: p1.id,
                source: None,
                among: actions::Candidates::Fixed(options),
                count: actions::Count::up_to(1),
                ordered: false,
            }))
        };
        let queue = actions::AskQueue(vec![
            may(BTreeSet::from([first])),
            may(BTreeSet::from([second])),
            actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id: event,
                player: p2.id,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([other])),
                count: actions::Count::up_to(1),
                ordered: false,
            })),
            actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId("701.9b/discard"),
                player: p1.id,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::exactly(1),
                ordered: false,
            })),
        ]);
        assert_eq!(
            first_queued(&queue),
            Some(actions::Choice::Pick(actions::PickChoice {
                id: event,
                player: p1.id,
                source: None,
                among: actions::Candidates::Fixed(BTreeSet::from([first, second])),
                count: actions::Count::up_to(2),
                ordered: false,
            }))
        );
        assert_eq!(first_queued(&actions::AskQueue::default()), None);
    }

    #[test]
    fn an_unshareable_pick_keeps_its_source() {
        let (game, [p1, ..]) = MockGame::new([P1, P2]);
        let first = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let second = game.zone_entity(p1, HAND).unwrap();
        let devour = |source: Entity, options: BTreeSet<Entity>| {
            actions::Ask(actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId("702.82a/devour"),
                player: p1.id,
                source: Some(source),
                among: actions::Candidates::Fixed(options),
                count: actions::Count::up_to(1),
                ordered: false,
            }))
        };
        let queue = actions::AskQueue(vec![
            devour(first, BTreeSet::from([first])),
            devour(second, BTreeSet::from([second])),
        ]);
        assert_eq!(
            first_queued(&queue),
            Some(actions::Choice::Pick(actions::PickChoice {
                id: actions::ChoiceId("702.82a/devour"),
                player: p1.id,
                source: Some(first),
                among: actions::Candidates::Fixed(BTreeSet::from([first])),
                count: actions::Count::up_to(1),
                ordered: false,
            })),
            "only shareable asks join, so a devour source is never dropped by guessing"
        );
    }
}
