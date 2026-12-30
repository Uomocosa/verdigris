use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Entity, Query, With};

use crate::cards;
use crate::rules;
use crate::sdk;
use crate::zones;

#[derive(SystemParam)]
pub struct ViewSource<'w, 's> {
    pub zones: zones::ZoneLookup<'w, 's>,
    pub contents: Query<'w, 's, &'static zones::ZoneContents>,
    pub permanents: Query<'w, 's, (Entity, &'static cards::Controller), With<cards::OnBattlefield>>,
    pub answers: rules::Rules<'w, 's>,
}

#[atomic_delegates]
impl ViewSource<'_, '_> {
    #[must_use]
    pub fn snapshot(&self, answers: Vec<sdk::Answer>) -> sdk::GameView {}
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::sdk::PlayerId;
    use crate::testing::*;

    use super::ViewSource;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |source: ViewSource| {
                let view = source.snapshot(Vec::new());
                assert_eq!(view.permanents.len(), 1);
                assert_eq!(view.permanents[0].controller, PlayerId(p1.id.to_bits()));
                assert!(view.zones.iter().any(|zone| zone.cards.len() == 12));
                assert_eq!(view.answers, Vec::new());
            })
            .unwrap();
        Ok(())
    }
}
