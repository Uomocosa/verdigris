use crate::LIBRARY;
use crate::players;
use crate::rules;
use crate::zones;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event_args::EventArgs;
use magic_vocabulary::terms;

pub fn resolve_top_card_of_library<E: EventArgs>(
    answers: &rules::Rules,
    player: terms::ArgId,
    event: &E,
) -> Option<logic::ArgValue> {
    let value = answers
        .resolve(rules::ArgRef::TriggerArg(player), event)
        .or_else(|| answers.resolve(rules::ArgRef::Arg(player), event))?;
    let player = match value {
        logic::ArgValue::Player(player) => player,
        logic::ArgValue::Entity(entity) => players::PlayerId(entity),
        logic::ArgValue::ObjectOrPlayer(found) => players::PlayerId(found.entity()),
        _ => return None,
    };
    let library = answers.zones.find(LIBRARY, Some(player))?;
    let contents = answers.entities.get(library).ok()?.get::<zones::ZoneContents>()?;
    contents.iter().next().copied().map(logic::ArgValue::Entity)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::LIBRARY;
    use crate::RESOLUTION_CAUSE;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::resolve_top_card_of_library;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [_, p2]) = MockGame::new([P1, P2.library([GRIZZLY_BEARS])]);
        let [bears] = game.player(p2).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let damage = events::DealDamage {
            source: *bears,
            recipient: *p2.id,
            amount: 2,
            cause: RESOLUTION_CAUSE,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    resolve_top_card_of_library(&answers, events::DealDamage::RECIPIENT, &damage),
                    Some(rules::ArgValue::Entity(*bears))
                );
            })
            .unwrap();
        Ok(())
    }
}
