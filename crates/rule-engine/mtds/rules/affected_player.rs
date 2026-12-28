use crate::cards;
use crate::players;
use crate::rules;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn affected_player<E: Event>(answers: &rules::Rules, event: &E) -> Option<players::PlayerId> {
    let arg = match event.affected().into_iter().next() {
        Some(affected) => {
            let entity = answers.entities.get(affected).ok()?;
            return if entity.contains::<players::Player>() {
                Some(players::PlayerId(affected))
            } else {
                entity
                    .get::<cards::Controller>()
                    .map(|cards::Controller(terms::PlayerId(player))| players::PlayerId(*player))
                    .or_else(|| {
                        entity
                            .get::<cards::Owner>()
                            .map(|cards::Owner(terms::PlayerId(player))| players::PlayerId(*player))
                    })
            };
        }
        None => match E::HOLDER {
            rules::ArgRef::Arg(id)
            | rules::ArgRef::ControllerOf(id)
            | rules::ArgRef::OwnerOf(id)
            | rules::ArgRef::SourceOf(id)
            | rules::ArgRef::DefendingPlayerOf(id)
            | rules::ArgRef::TriggerArg(id)
            | rules::ArgRef::ControllerOfTriggerArg(id) => id,
            rules::ArgRef::NewObjectIn { .. }
            | rules::ArgRef::TopCardOfLibrary { .. }
            | rules::ArgRef::Entity(_)
            | rules::ArgRef::Created
            | rules::ArgRef::Chosen
            | rules::ArgRef::GiftRecipient
            | rules::ArgRef::ExiledByPair
            | rules::ArgRef::ChosenTargetPlayer(_)
            | rules::ArgRef::LookedOne
            | rules::ArgRef::LookedRest
            | rules::ArgRef::ExiledLast
            | rules::ArgRef::ExiledNotCast
            | rules::ArgRef::RevealedChosen
            | rules::ArgRef::RevealedNotCast
            | rules::ArgRef::EachPlayer
            | rules::ArgRef::OtherOpponents => return None,
        },
    };
    answers.resolve(rules::ArgRef::ControllerOf(arg), event)?.player()
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::affected_player;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield_owned_by(&P2, [GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let from = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let to = game.zone_entity(p2, GRAVEYARD).unwrap();
        let buried = events::MoveToZone {
            exiled_by: None,
            object: *bears,
            from: Some(from),
            to,
            cause: rules::EventId("701.8a/destroy"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            then: None,
        };
        let damage = events::DealDamage {
            source: *bears,
            recipient: *p2.id,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(affected_player(&answers, &buried), Some(p1.id));
                assert_eq!(affected_player(&answers, &damage), Some(p2.id));
            })
            .unwrap();
        Ok(())
    }
}
