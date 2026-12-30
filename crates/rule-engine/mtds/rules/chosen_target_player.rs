use bevy::prelude::Entity;
use magic_vocabulary::events;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event_args::EventArgs;

use crate::players;
use crate::rules;
use crate::stack;

pub fn chosen_target_player<E: EventArgs>(
    answers: &rules::Rules,
    index: u32,
    event: &E,
) -> Option<logic::ArgValue> {
    let spell_or_ability = event.arg(events::AbilityContext::SPELL_OR_ABILITY)?.entity()?;
    let found = answers.entities.get(spell_or_ability).ok()?;
    let target: Entity = if let Some(chosen) = found.get::<stack::ChosenTargets>() {
        *chosen.targets.get(usize::try_from(index).ok()?)?
    } else if index == 0 {
        **found.get::<stack::ChosenTarget>()?
    } else {
        return None;
    };
    let target_found = answers.entities.get(target).ok()?;
    target_found
        .get::<players::Player>()
        .map(|_| logic::ArgValue::Player(players::PlayerId(target)))
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::chosen_target_player;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(chosen_target_player(&answers, 0, &context), None);
            })
            .unwrap();
        Ok(())
    }
}
