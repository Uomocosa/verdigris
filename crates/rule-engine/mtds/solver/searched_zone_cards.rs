use bevy::prelude::Entity;
use frogmyr::Facts;

use crate::datalog;
use crate::players;
use crate::rules;
use crate::zones;
use magic_vocabulary::terms;

pub fn searched_zone_cards(
    answers: &rules::Rules,
    facts: &mut Facts,
    zone: terms::Zone,
    player: players::PlayerId,
) -> Vec<Entity> {
    let searched = zones::ZoneName::from(zone);
    let mut cards: Vec<Entity> = answers
        .entities
        .iter()
        .filter_map(|entity| {
            let in_zone = entity.get::<zones::InZone>()?;
            let (_, found, owner) = answers.zones.get(**in_zone).ok()?;
            (*found == searched && owner.is_some_and(|owner| ***owner == *player))
                .then(|| entity.id())
        })
        .collect();
    cards.sort();
    for card in &cards {
        datalog::Solver::entity_facts(answers, facts, *card);
    }
    cards
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use frogmyr::Facts;
    use frogmyr::Value;

    use crate::LIBRARY;
    use crate::YOU;
    use crate::datalog;
    use crate::rules;
    use crate::testing::*;

    use super::searched_zone_cards;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.library([MOUNTAIN]), P2]);
        let [mountain] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MOUNTAIN)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut facts = Facts::default();
                let cards =
                    searched_zone_cards(&answers, &mut facts, LIBRARY.of(YOU).into(), p1.id);
                assert_eq!(cards, vec![*mountain]);
                assert!(
                    facts.contains(
                        &datalog::Solver::OBJECT,
                        &[Value::Entity(mountain.to_bits())]
                    ),
                    "the searched card's facts are added"
                );
            })
            .unwrap();
        Ok(())
    }
}
