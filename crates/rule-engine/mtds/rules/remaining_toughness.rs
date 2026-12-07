use bevy::prelude::Entity;

use crate::cards;
use crate::damage;
use crate::rules;
use crate::zones;

pub fn remaining_toughness(answers: &rules::Rules, subject: Entity, look_back: bool) -> u32 {
    let found = answers.entities.get(subject).ok();
    let last_known = look_back
        .then(|| {
            found.as_ref().and_then(|entity| {
                entity.get::<zones::LastKnown>().and_then(|known| known.power_toughness)
            })
        })
        .flatten();
    let live = found
        .as_ref()
        .and_then(|entity| entity.get::<cards::EffectivePT>().map(|effective| **effective));
    let damage = found
        .as_ref()
        .and_then(bevy::ecs::world::EntityRef::get::<damage::Damage>)
        .map_or(0, |marked| **marked);
    bevy::log::trace!(
        target: "verdigris::613.1",
        ?subject,
        look_back,
        ?last_known,
        ?live,
        ?damage,
        "remaining toughness read"
    );
    last_known
        .or(live)
        .map_or(0, |effective| {
            u32::try_from(effective.toughness).unwrap_or_default()
        })
        .saturating_sub(damage)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;

    use super::remaining_toughness;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(remaining_toughness(&answers, *bears, false), 2);
            })
            .unwrap();
        Ok(())
    }
}
